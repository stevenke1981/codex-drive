CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TYPE workspace_role AS ENUM ('owner', 'admin', 'member', 'viewer');
CREATE TYPE node_kind AS ENUM ('folder', 'file');
CREATE TYPE node_status AS ENUM ('pending', 'available', 'quarantined', 'deleted');
CREATE TYPE upload_status AS ENUM ('pending', 'uploading', 'completing', 'pending_scan', 'available', 'aborted', 'expired');
CREATE TYPE quota_event_type AS ENUM ('reserve', 'commit', 'release', 'delete', 'restore');

CREATE TABLE users (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  email text NOT NULL UNIQUE,
  password_hash text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE workspaces (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  name text NOT NULL,
  quota_bytes bigint NOT NULL CHECK (quota_bytes >= 0),
  used_bytes bigint NOT NULL DEFAULT 0 CHECK (used_bytes >= 0),
  reserved_bytes bigint NOT NULL DEFAULT 0 CHECK (reserved_bytes >= 0),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (used_bytes + reserved_bytes <= quota_bytes)
);

CREATE TABLE workspace_members (
  workspace_id uuid NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  role workspace_role NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (workspace_id, user_id)
);

CREATE TABLE sessions (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  refresh_token_hash text NOT NULL UNIQUE,
  csrf_token_hash text NOT NULL,
  expires_at timestamptz NOT NULL,
  revoked_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE nodes (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  workspace_id uuid NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  parent_id uuid,
  kind node_kind NOT NULL,
  name text NOT NULL CHECK (length(name) BETWEEN 1 AND 255),
  normalized_name text NOT NULL CHECK (length(normalized_name) BETWEEN 1 AND 255),
  current_version_id uuid,
  size bigint NOT NULL DEFAULT 0 CHECK (size >= 0),
  mime_type text,
  status node_status NOT NULL DEFAULT 'pending',
  deleted_at timestamptz,
  created_by uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK ((kind = 'folder' AND size = 0) OR kind = 'file'),
  UNIQUE (id, workspace_id),
  CONSTRAINT nodes_parent_same_workspace_fkey
    FOREIGN KEY (parent_id, workspace_id) REFERENCES nodes(id, workspace_id) ON DELETE RESTRICT
);

CREATE UNIQUE INDEX nodes_active_name_unique
  ON nodes (workspace_id, COALESCE(parent_id, '00000000-0000-0000-0000-000000000000'::uuid), normalized_name)
  WHERE deleted_at IS NULL;
CREATE INDEX nodes_workspace_parent_active_idx ON nodes (workspace_id, parent_id, updated_at DESC, id DESC) WHERE deleted_at IS NULL;

CREATE TABLE file_versions (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  node_id uuid NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  object_key text NOT NULL UNIQUE,
  version_number integer NOT NULL CHECK (version_number > 0),
  size bigint NOT NULL CHECK (size >= 0),
  sha256 bytea NOT NULL CHECK (octet_length(sha256) = 32),
  created_by uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  created_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (node_id, version_number)
);
ALTER TABLE nodes ADD CONSTRAINT nodes_current_version_fkey FOREIGN KEY (current_version_id) REFERENCES file_versions(id) ON DELETE RESTRICT;

CREATE TABLE personal_access_tokens (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id uuid NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  name text NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
  token_prefix text NOT NULL CHECK (length(token_prefix) BETWEEN 6 AND 16),
  token_hash bytea NOT NULL UNIQUE,
  scopes text[] NOT NULL CHECK (cardinality(scopes) > 0),
  folder_boundary_id uuid,
  expires_at timestamptz,
  revoked_at timestamptz,
  last_used_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (user_id, name),
  CONSTRAINT personal_access_tokens_boundary_same_workspace_fkey
    FOREIGN KEY (folder_boundary_id, workspace_id) REFERENCES nodes(id, workspace_id) ON DELETE RESTRICT
);
CREATE INDEX personal_access_tokens_active_idx ON personal_access_tokens (token_prefix) WHERE revoked_at IS NULL;

CREATE TABLE audit_events (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  workspace_id uuid NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  actor_user_id uuid REFERENCES users(id) ON DELETE SET NULL,
  pat_id uuid REFERENCES personal_access_tokens(id) ON DELETE SET NULL,
  action text NOT NULL CHECK (length(action) BETWEEN 1 AND 120),
  resource_type text NOT NULL CHECK (length(resource_type) BETWEEN 1 AND 80),
  resource_id uuid,
  request_id uuid NOT NULL DEFAULT gen_random_uuid(),
  ip_address inet,
  metadata jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_events_workspace_created_idx ON audit_events (workspace_id, created_at DESC, id DESC);
CREATE INDEX audit_events_pat_created_idx ON audit_events (pat_id, created_at DESC) WHERE pat_id IS NOT NULL;
