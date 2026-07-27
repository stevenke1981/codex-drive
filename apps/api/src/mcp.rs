use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use rand::TryRngCore;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Row, Transaction, postgres::PgRow};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::{
    ApiError,
    auth::{Actor, bearer_token, may_write, require_actor},
    db::AppState,
};

const ALLOWED_SCOPES: &[&str] = &[
    "drive.list",
    "drive.search",
    "drive.stat",
    "drive.read_text",
    "drive.download_url",
    "drive.upload_init",
    "drive.upload_complete",
    "drive.mkdir",
];

struct AuditEntry<'a> {
    workspace_id: Uuid,
    actor_user_id: Option<Uuid>,
    pat_id: Option<Uuid>,
    action: &'a str,
    resource_type: &'a str,
    resource_id: Option<Uuid>,
    metadata: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePatRequest {
    pub name: String,
    pub scopes: Vec<String>,
    pub folder_boundary_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePatResponse {
    pub id: Uuid,
    pub name: String,
    pub token: String,
    pub scopes: Vec<String>,
    pub folder_boundary_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatSummary {
    pub id: Uuid,
    pub name: String,
    pub token_prefix: String,
    pub scopes: Vec<String>,
    pub folder_boundary_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

pub async fn create_pat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreatePatRequest>,
) -> Result<Json<CreatePatResponse>, ApiError> {
    let actor = require_actor(&headers, &state).await?;
    validate_pat_request(&actor, &request)?;
    if let Some(boundary) = request.folder_boundary_id {
        ensure_folder_in_workspace(&state.pool, actor.workspace_id, boundary).await?;
    }

    let token = generate_token()?;
    let token_prefix = token_prefix(&token)?;
    let token_hash = hash_token(&state.pat_pepper, &token);
    let mut transaction = state.pool.begin().await.map_err(ApiError::database)?;
    let id = sqlx::query_scalar(
        "INSERT INTO personal_access_tokens \
         (user_id, workspace_id, name, token_prefix, token_hash, scopes, folder_boundary_id, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(actor.user_id)
    .bind(actor.workspace_id)
    .bind(request.name.trim())
    .bind(&token_prefix)
    .bind(&token_hash)
    .bind(&request.scopes)
    .bind(request.folder_boundary_id)
    .bind(request.expires_at)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) { ApiError::Conflict("A token with this name already exists".into()) } else { ApiError::database(error) }
    })?;
    audit_transaction(&mut transaction, AuditEntry {
        workspace_id: actor.workspace_id, actor_user_id: Some(actor.user_id), pat_id: None,
        action: "pat.create", resource_type: "personal_access_token", resource_id: Some(id),
        metadata: json!({"scopes": request.scopes, "folder_boundary_id": request.folder_boundary_id}),
    })
    .await?;
    transaction.commit().await.map_err(ApiError::database)?;
    Ok(Json(CreatePatResponse {
        id,
        name: request.name.trim().into(),
        token,
        scopes: request.scopes,
        folder_boundary_id: request.folder_boundary_id,
        expires_at: request.expires_at,
    }))
}

pub async fn list_pats(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<PatSummary>>, ApiError> {
    let actor = require_actor(&headers, &state).await?;
    let rows = sqlx::query(
        "SELECT id, name, token_prefix, scopes, folder_boundary_id, expires_at, revoked_at, last_used_at, created_at \
         FROM personal_access_tokens WHERE user_id = $1 AND workspace_id = $2 ORDER BY created_at DESC",
    )
    .bind(actor.user_id)
    .bind(actor.workspace_id)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::database)?;
    let pats = rows
        .into_iter()
        .map(pat_summary)
        .collect::<Result<Vec<_>, _>>()?;
    audit(
        &state.pool,
        AuditEntry {
            workspace_id: actor.workspace_id,
            actor_user_id: Some(actor.user_id),
            pat_id: None,
            action: "pat.list",
            resource_type: "personal_access_token",
            resource_id: None,
            metadata: json!({}),
        },
    )
    .await?;
    Ok(Json(pats))
}

pub async fn revoke_pat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<(), ApiError> {
    let actor = require_actor(&headers, &state).await?;
    let mut transaction = state.pool.begin().await.map_err(ApiError::database)?;
    let affected = sqlx::query(
        "UPDATE personal_access_tokens SET revoked_at = COALESCE(revoked_at, now()) \
         WHERE id = $1 AND user_id = $2 AND workspace_id = $3",
    )
    .bind(id)
    .bind(actor.user_id)
    .bind(actor.workspace_id)
    .execute(&mut *transaction)
    .await
    .map_err(ApiError::database)?;
    if affected.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    audit_transaction(
        &mut transaction,
        AuditEntry {
            workspace_id: actor.workspace_id,
            actor_user_id: Some(actor.user_id),
            pat_id: None,
            action: "pat.revoke",
            resource_type: "personal_access_token",
            resource_id: Some(id),
            metadata: json!({}),
        },
    )
    .await?;
    transaction.commit().await.map_err(ApiError::database)?;
    Ok(())
}

#[derive(Deserialize)]
pub struct McpCall {
    pub tool: String,
    #[serde(default)]
    pub arguments: Value,
}

pub async fn invoke_mcp(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(call): Json<McpCall>,
) -> Result<Json<Value>, ApiError> {
    let pat = require_pat(&headers, &state).await?;
    let scope = scope_for_tool(&call.tool)?;
    audit(
        &state.pool,
        AuditEntry {
            workspace_id: pat.workspace_id,
            actor_user_id: Some(pat.user_id),
            pat_id: Some(pat.id),
            action: "mcp.invoke",
            resource_type: "mcp_tool",
            resource_id: None,
            metadata: json!({"tool": call.tool, "scope": scope}),
        },
    )
    .await?;
    if !pat.scopes.contains(scope) {
        return Err(ApiError::Forbidden);
    }
    if matches!(
        scope,
        "drive.upload_init" | "drive.upload_complete" | "drive.mkdir"
    ) && !may_write(&pat.role)
    {
        return Err(ApiError::Forbidden);
    }
    let data = match call.tool.as_str() {
        "drive.list" => list_nodes(&state.pool, &pat, call.arguments).await?,
        "drive.search" => search_nodes(&state.pool, &pat, call.arguments).await?,
        "drive.stat" => stat_node(&state.pool, &pat, call.arguments).await?,
        "drive.mkdir" => create_folder(&state.pool, &pat, call.arguments).await?,
        "drive.read_text"
        | "drive.download_url"
        | "drive.upload_init"
        | "drive.upload_complete" => {
            return Err(ApiError::NotImplemented(
                "This tool becomes available when its storage workflow is configured".into(),
            ));
        }
        _ => return Err(ApiError::BadRequest("Unknown MCP tool".into())),
    };
    sqlx::query("UPDATE personal_access_tokens SET last_used_at = now() WHERE id = $1")
        .bind(pat.id)
        .execute(&state.pool)
        .await
        .map_err(ApiError::database)?;
    Ok(Json(json!({"tool": call.tool, "data": data})))
}

pub async fn list_audit_events(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Value>>, ApiError> {
    let actor = require_actor(&headers, &state).await?;
    if !matches!(actor.role.as_str(), "owner" | "admin") {
        return Err(ApiError::Forbidden);
    }
    let rows = sqlx::query(
        "SELECT id, actor_user_id, pat_id, action, resource_type, resource_id, request_id, metadata, created_at \
         FROM audit_events WHERE workspace_id = $1 ORDER BY created_at DESC, id DESC LIMIT 100",
    )
    .bind(actor.workspace_id)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::database)?;
    Ok(Json(
        rows.into_iter()
            .map(audit_json)
            .collect::<Result<Vec<_>, _>>()?,
    ))
}

#[derive(Clone)]
struct PatActor {
    id: Uuid,
    user_id: Uuid,
    workspace_id: Uuid,
    role: String,
    scopes: HashSet<String>,
    folder_boundary_id: Option<Uuid>,
}

async fn require_pat(headers: &HeaderMap, state: &AppState) -> Result<PatActor, ApiError> {
    let token = bearer_token(headers)?;
    let prefix = token_prefix(token)?;
    let row = sqlx::query(
        "SELECT pat.id, pat.user_id, pat.workspace_id, pat.token_hash, pat.scopes, pat.folder_boundary_id, member.role::text AS role \
         FROM personal_access_tokens pat \
         JOIN workspace_members member ON member.workspace_id = pat.workspace_id AND member.user_id = pat.user_id \
         WHERE pat.token_prefix = $1 AND pat.revoked_at IS NULL AND (pat.expires_at IS NULL OR pat.expires_at > now())",
    )
    .bind(prefix)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::database)?
    .ok_or(ApiError::Unauthorized)?;
    let expected: Vec<u8> = row.try_get("token_hash").map_err(ApiError::database)?;
    let actual = hash_token(&state.pat_pepper, token);
    if expected.len() != actual.len() || expected.ct_eq(&actual).unwrap_u8() != 1 {
        return Err(ApiError::Unauthorized);
    }
    Ok(PatActor {
        id: row.try_get("id").map_err(ApiError::database)?,
        user_id: row.try_get("user_id").map_err(ApiError::database)?,
        workspace_id: row.try_get("workspace_id").map_err(ApiError::database)?,
        role: row.try_get("role").map_err(ApiError::database)?,
        scopes: row
            .try_get::<Vec<String>, _>("scopes")
            .map_err(ApiError::database)?
            .into_iter()
            .collect(),
        folder_boundary_id: row
            .try_get("folder_boundary_id")
            .map_err(ApiError::database)?,
    })
}

#[derive(Deserialize)]
struct ListArguments {
    parent_id: Option<Uuid>,
    limit: Option<i64>,
}

async fn list_nodes(pool: &PgPool, pat: &PatActor, arguments: Value) -> Result<Value, ApiError> {
    let arguments: ListArguments = serde_json::from_value(arguments)
        .map_err(|_| ApiError::BadRequest("Invalid drive.list arguments".into()))?;
    let parent_id = arguments.parent_id.or(pat.folder_boundary_id);
    if let Some(parent_id) = parent_id {
        ensure_boundary(pool, pat, parent_id).await?;
    }
    let limit = arguments.limit.unwrap_or(100).clamp(1, 100);
    let rows = sqlx::query(
        "SELECT id, parent_id, kind::text AS kind, name, size, mime_type, status::text AS status, updated_at \
         FROM nodes WHERE workspace_id = $1 AND parent_id IS NOT DISTINCT FROM $2 AND deleted_at IS NULL \
         ORDER BY normalized_name ASC, id ASC LIMIT $3",
    )
    .bind(pat.workspace_id).bind(parent_id).bind(limit).fetch_all(pool).await.map_err(ApiError::database)?;
    Ok(
        json!({"items": rows.into_iter().map(node_json).collect::<Result<Vec<_>, _>>()?, "parent_id": parent_id}),
    )
}

#[derive(Deserialize)]
struct SearchArguments {
    query: String,
    limit: Option<i64>,
}

async fn search_nodes(pool: &PgPool, pat: &PatActor, arguments: Value) -> Result<Value, ApiError> {
    let arguments: SearchArguments = serde_json::from_value(arguments)
        .map_err(|_| ApiError::BadRequest("Invalid drive.search arguments".into()))?;
    let term = arguments.query.trim();
    if term.is_empty() {
        return Err(ApiError::BadRequest("Search query is required".into()));
    }
    let limit = arguments.limit.unwrap_or(100).clamp(1, 100);
    let rows = if let Some(boundary) = pat.folder_boundary_id {
        sqlx::query(
            "WITH RECURSIVE descendants AS ( \
                SELECT id FROM nodes WHERE id = $1 AND workspace_id = $2 AND deleted_at IS NULL \
                UNION \
                SELECT node.id FROM nodes node JOIN descendants parent ON node.parent_id = parent.id \
                WHERE node.workspace_id = $2 AND node.deleted_at IS NULL \
             ) \
             SELECT node.id, node.parent_id, node.kind::text AS kind, node.name, node.size, node.mime_type, node.status::text AS status, node.updated_at \
             FROM nodes node JOIN descendants allowed ON allowed.id = node.id \
             WHERE node.normalized_name LIKE '%' || lower($3) || '%' ORDER BY node.normalized_name ASC, node.id ASC LIMIT $4",
        ).bind(boundary).bind(pat.workspace_id).bind(term).bind(limit).fetch_all(pool).await
    } else {
        sqlx::query(
            "SELECT id, parent_id, kind::text AS kind, name, size, mime_type, status::text AS status, updated_at \
             FROM nodes WHERE workspace_id = $1 AND deleted_at IS NULL AND normalized_name LIKE '%' || lower($2) || '%' \
             ORDER BY normalized_name ASC, id ASC LIMIT $3",
        ).bind(pat.workspace_id).bind(term).bind(limit).fetch_all(pool).await
    }.map_err(ApiError::database)?;
    Ok(json!({"items": rows.into_iter().map(node_json).collect::<Result<Vec<_>, _>>()?}))
}

#[derive(Deserialize)]
struct NodeArguments {
    id: Uuid,
}

async fn stat_node(pool: &PgPool, pat: &PatActor, arguments: Value) -> Result<Value, ApiError> {
    let arguments: NodeArguments = serde_json::from_value(arguments)
        .map_err(|_| ApiError::BadRequest("Invalid drive.stat arguments".into()))?;
    ensure_boundary(pool, pat, arguments.id).await?;
    let row = sqlx::query(
        "SELECT id, parent_id, kind::text AS kind, name, size, mime_type, status::text AS status, updated_at \
         FROM nodes WHERE id = $1 AND workspace_id = $2 AND deleted_at IS NULL",
    ).bind(arguments.id).bind(pat.workspace_id).fetch_optional(pool).await.map_err(ApiError::database)?.ok_or(ApiError::NotFound)?;
    node_json(row)
}

#[derive(Deserialize)]
struct CreateFolderArguments {
    parent_id: Option<Uuid>,
    name: String,
}

async fn create_folder(pool: &PgPool, pat: &PatActor, arguments: Value) -> Result<Value, ApiError> {
    let arguments: CreateFolderArguments = serde_json::from_value(arguments)
        .map_err(|_| ApiError::BadRequest("Invalid drive.mkdir arguments".into()))?;
    let name = arguments.name.trim();
    if name.is_empty() || name.len() > 255 || name.contains('/') || name.contains('\\') {
        return Err(ApiError::BadRequest("Folder name is invalid".into()));
    }
    let parent_id = arguments.parent_id.or(pat.folder_boundary_id);
    if let Some(parent_id) = parent_id {
        ensure_folder_in_workspace(pool, pat.workspace_id, parent_id).await?;
        ensure_boundary(pool, pat, parent_id).await?;
    }
    let row = sqlx::query(
        "INSERT INTO nodes (workspace_id, parent_id, kind, name, normalized_name, created_by) \
         VALUES ($1, $2, 'folder', $3, lower($3), $4) \
         RETURNING id, parent_id, kind::text AS kind, name, size, mime_type, status::text AS status, updated_at",
    ).bind(pat.workspace_id).bind(parent_id).bind(name).bind(pat.user_id).fetch_one(pool).await.map_err(|error| {
        if is_unique_violation(&error) { ApiError::Conflict("A folder with this name already exists".into()) } else { ApiError::database(error) }
    })?;
    node_json(row)
}

async fn ensure_folder_in_workspace(
    pool: &PgPool,
    workspace_id: Uuid,
    folder_id: Uuid,
) -> Result<(), ApiError> {
    let exists = sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM nodes WHERE id = $1 AND workspace_id = $2 AND kind = 'folder' AND deleted_at IS NULL)")
        .bind(folder_id).bind(workspace_id).fetch_one(pool).await.map_err(ApiError::database)?;
    if exists {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}

async fn ensure_boundary(pool: &PgPool, pat: &PatActor, node_id: Uuid) -> Result<(), ApiError> {
    let Some(boundary) = pat.folder_boundary_id else {
        return Ok(());
    };
    let permitted = sqlx::query_scalar::<_, bool>(
        "WITH RECURSIVE ancestors AS ( \
            SELECT id, parent_id FROM nodes WHERE id = $1 AND workspace_id = $2 AND deleted_at IS NULL \
            UNION \
            SELECT node.id, node.parent_id FROM nodes node JOIN ancestors child ON child.parent_id = node.id \
            WHERE node.workspace_id = $2 AND node.deleted_at IS NULL \
         ) SELECT EXISTS(SELECT 1 FROM ancestors WHERE id = $3)",
    ).bind(node_id).bind(pat.workspace_id).bind(boundary).fetch_one(pool).await.map_err(ApiError::database)?;
    if permitted {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

fn validate_pat_request(actor: &Actor, request: &CreatePatRequest) -> Result<(), ApiError> {
    if request.name.trim().is_empty() || request.name.len() > 120 || request.scopes.is_empty() {
        return Err(ApiError::BadRequest(
            "Token name and at least one scope are required".into(),
        ));
    }
    let mut seen = HashSet::new();
    for scope in &request.scopes {
        if !ALLOWED_SCOPES.contains(&scope.as_str()) || !seen.insert(scope) {
            return Err(ApiError::BadRequest(
                "PAT scopes are invalid or duplicated".into(),
            ));
        }
        if matches!(
            scope.as_str(),
            "drive.upload_init" | "drive.upload_complete" | "drive.mkdir"
        ) && !may_write(&actor.role)
        {
            return Err(ApiError::Forbidden);
        }
    }
    if request.expires_at.is_some_and(|value| value <= Utc::now()) {
        return Err(ApiError::BadRequest(
            "PAT expiration must be in the future".into(),
        ));
    }
    Ok(())
}

fn generate_token() -> Result<String, ApiError> {
    let mut bytes = [0_u8; 32];
    rand::rngs::OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| ApiError::Internal)?;
    let secret = URL_SAFE_NO_PAD.encode(bytes);
    let prefix = URL_SAFE_NO_PAD.encode(&bytes[..6]);
    Ok(format!("cdxpat.{prefix}.{secret}"))
}

fn token_prefix(token: &str) -> Result<String, ApiError> {
    let mut segments = token.split('.');
    match (
        segments.next(),
        segments.next(),
        segments.next(),
        segments.next(),
    ) {
        (Some("cdxpat"), Some(prefix), Some(secret), None)
            if !prefix.is_empty() && !secret.is_empty() =>
        {
            Ok(prefix.into())
        }
        _ => Err(ApiError::Unauthorized),
    }
}

fn hash_token(pepper: &str, token: &str) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(pepper.as_bytes());
    hasher.update([0]);
    hasher.update(token.as_bytes());
    hasher.finalize().to_vec()
}

fn scope_for_tool(tool: &str) -> Result<&str, ApiError> {
    if ALLOWED_SCOPES.contains(&tool) {
        Ok(tool)
    } else {
        Err(ApiError::BadRequest("Unknown MCP tool".into()))
    }
}

fn pat_summary(row: PgRow) -> Result<PatSummary, ApiError> {
    Ok(PatSummary {
        id: row.try_get("id").map_err(ApiError::database)?,
        name: row.try_get("name").map_err(ApiError::database)?,
        token_prefix: row.try_get("token_prefix").map_err(ApiError::database)?,
        scopes: row.try_get("scopes").map_err(ApiError::database)?,
        folder_boundary_id: row
            .try_get("folder_boundary_id")
            .map_err(ApiError::database)?,
        expires_at: row.try_get("expires_at").map_err(ApiError::database)?,
        revoked_at: row.try_get("revoked_at").map_err(ApiError::database)?,
        last_used_at: row.try_get("last_used_at").map_err(ApiError::database)?,
        created_at: row.try_get("created_at").map_err(ApiError::database)?,
    })
}

fn node_json(row: PgRow) -> Result<Value, ApiError> {
    Ok(
        json!({"id": row.try_get::<Uuid, _>("id").map_err(ApiError::database)?, "parent_id": row.try_get::<Option<Uuid>, _>("parent_id").map_err(ApiError::database)?, "kind": row.try_get::<String, _>("kind").map_err(ApiError::database)?, "name": row.try_get::<String, _>("name").map_err(ApiError::database)?, "size": row.try_get::<i64, _>("size").map_err(ApiError::database)?, "mime_type": row.try_get::<Option<String>, _>("mime_type").map_err(ApiError::database)?, "status": row.try_get::<String, _>("status").map_err(ApiError::database)?, "updated_at": row.try_get::<DateTime<Utc>, _>("updated_at").map_err(ApiError::database)?}),
    )
}

fn audit_json(row: PgRow) -> Result<Value, ApiError> {
    Ok(
        json!({"id": row.try_get::<Uuid, _>("id").map_err(ApiError::database)?, "actor_user_id": row.try_get::<Option<Uuid>, _>("actor_user_id").map_err(ApiError::database)?, "pat_id": row.try_get::<Option<Uuid>, _>("pat_id").map_err(ApiError::database)?, "action": row.try_get::<String, _>("action").map_err(ApiError::database)?, "resource_type": row.try_get::<String, _>("resource_type").map_err(ApiError::database)?, "resource_id": row.try_get::<Option<Uuid>, _>("resource_id").map_err(ApiError::database)?, "request_id": row.try_get::<Uuid, _>("request_id").map_err(ApiError::database)?, "metadata": row.try_get::<Value, _>("metadata").map_err(ApiError::database)?, "created_at": row.try_get::<DateTime<Utc>, _>("created_at").map_err(ApiError::database)?}),
    )
}

async fn audit(pool: &PgPool, event: AuditEntry<'_>) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO audit_events (workspace_id, actor_user_id, pat_id, action, resource_type, resource_id, metadata) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(event.workspace_id).bind(event.actor_user_id).bind(event.pat_id).bind(event.action).bind(event.resource_type).bind(event.resource_id).bind(event.metadata).execute(pool).await.map_err(ApiError::database)?;
    Ok(())
}

async fn audit_transaction(
    transaction: &mut Transaction<'_, Postgres>,
    event: AuditEntry<'_>,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO audit_events (workspace_id, actor_user_id, pat_id, action, resource_type, resource_id, metadata) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(event.workspace_id).bind(event.actor_user_id).bind(event.pat_id).bind(event.action).bind(event.resource_type).bind(event.resource_id).bind(event.metadata).execute(&mut **transaction).await.map_err(ApiError::database)?;
    Ok(())
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(database_error) if database_error.code().as_deref() == Some("23505"))
}
