use std::{
    collections::HashMap,
    env,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use rand::TryRngCore;
use sqlx::{PgPool, postgres::PgPoolOptions};
use thiserror::Error;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub jwt_secret: String,
    pub pat_pepper: String,
    login_attempts: Arc<Mutex<HashMap<String, LoginAttempt>>>,
}

#[derive(Clone, Copy)]
struct LoginAttempt {
    failures: u8,
    blocked_until: Option<Instant>,
}

#[derive(Debug, Error)]
pub enum StartupError {
    #[error("DATABASE_URL is required when starting the data API")]
    MissingDatabaseUrl,
    #[error("failed to connect to PostgreSQL: {0}")]
    Database(#[from] sqlx::Error),
    #[error("failed to apply migrations: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("initial administrator configuration is incomplete")]
    MissingInitialAdmin,
    #[error("JWT_ACCESS_SECRET and PAT_PEPPER must be configured")]
    MissingSecurityConfiguration,
    #[error("failed to hash initial administrator password")]
    PasswordHash,
}

impl AppState {
    pub async fn from_environment() -> Result<Self, StartupError> {
        let database_url =
            env::var("DATABASE_URL").map_err(|_| StartupError::MissingDatabaseUrl)?;
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(&database_url)
            .await?;

        sqlx::migrate!("../../migrations").run(&pool).await?;

        let state = Self {
            pool,
            jwt_secret: required_secret("JWT_ACCESS_SECRET")?,
            pat_pepper: required_secret("PAT_PEPPER")?,
            login_attempts: Arc::new(Mutex::new(HashMap::new())),
        };
        state.seed_initial_administrator().await?;
        Ok(state)
    }

    pub fn for_test(pool: PgPool) -> Self {
        Self {
            pool,
            jwt_secret: "test-jwt-secret".into(),
            pat_pepper: "test-pat-pepper".into(),
            login_attempts: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn login_is_throttled(&self, email: &str) -> bool {
        let mut attempts = self.login_attempts.lock().expect("login throttle lock");
        let Some(attempt) = attempts.get(email).copied() else {
            return false;
        };
        if attempt
            .blocked_until
            .is_some_and(|until| until > Instant::now())
        {
            return true;
        }
        if attempt.blocked_until.is_some() {
            attempts.remove(email);
        }
        false
    }

    pub fn record_failed_login(&self, email: &str) {
        let mut attempts = self.login_attempts.lock().expect("login throttle lock");
        let entry = attempts.entry(email.to_owned()).or_insert(LoginAttempt {
            failures: 0,
            blocked_until: None,
        });
        entry.failures = entry.failures.saturating_add(1);
        if entry.failures >= 5 {
            entry.blocked_until = Some(Instant::now() + Duration::from_secs(60));
        }
    }

    pub fn clear_failed_logins(&self, email: &str) {
        self.login_attempts
            .lock()
            .expect("login throttle lock")
            .remove(email);
    }

    async fn seed_initial_administrator(&self) -> Result<(), StartupError> {
        let email =
            env::var("INITIAL_ADMIN_EMAIL").map_err(|_| StartupError::MissingInitialAdmin)?;
        let password =
            env::var("INITIAL_ADMIN_PASSWORD").map_err(|_| StartupError::MissingInitialAdmin)?;
        let quota_bytes = env::var("DEFAULT_WORKSPACE_QUOTA_BYTES")
            .ok()
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(107_374_182_400);

        let existing = sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE email = $1")
            .bind(&email)
            .fetch_optional(&self.pool)
            .await?;
        let user_id = match existing {
            Some(id) => id,
            None => {
                let mut salt_bytes = [0_u8; 16];
                rand::rngs::OsRng
                    .try_fill_bytes(&mut salt_bytes)
                    .map_err(|_| StartupError::PasswordHash)?;
                let salt =
                    SaltString::encode_b64(&salt_bytes).map_err(|_| StartupError::PasswordHash)?;
                let password_hash = Argon2::default()
                    .hash_password(password.as_bytes(), &salt)
                    .map_err(|_| StartupError::PasswordHash)?
                    .to_string();
                sqlx::query_scalar::<_, Uuid>(
                    "INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id",
                )
                .bind(&email)
                .bind(password_hash)
                .fetch_one(&self.pool)
                .await?
            }
        };

        let workspace_id = sqlx::query_scalar::<_, Uuid>(
            "SELECT workspace_id FROM workspace_members WHERE user_id = $1 ORDER BY created_at ASC LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;
        if workspace_id.is_none() {
            let mut transaction = self.pool.begin().await?;
            let workspace_id = sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO workspaces (name, quota_bytes) VALUES ($1, $2) RETURNING id",
            )
            .bind("My Drive")
            .bind(quota_bytes)
            .fetch_one(&mut *transaction)
            .await?;
            sqlx::query(
                "INSERT INTO workspace_members (workspace_id, user_id, role) VALUES ($1, $2, 'owner')",
            )
            .bind(workspace_id)
            .bind(user_id)
            .execute(&mut *transaction)
            .await?;
            transaction.commit().await?;
        }
        Ok(())
    }
}

fn required_secret(name: &str) -> Result<String, StartupError> {
    let value = env::var(name).map_err(|_| StartupError::MissingSecurityConfiguration)?;
    if value.trim().len() < 32 || value == "change-me" {
        return Err(StartupError::MissingSecurityConfiguration);
    }
    Ok(value)
}
