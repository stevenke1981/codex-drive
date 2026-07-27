# 資料模型

核心表：

- users
- workspaces
- workspace_members
- sessions
- nodes
- file_versions
- upload_sessions
- upload_parts
- quota_ledgers
- share_links
- personal_access_tokens
- audit_events
- background_jobs

## nodes

- id UUID
- workspace_id UUID
- parent_id UUID nullable
- kind folder | file
- name text
- normalized_name text
- current_version_id UUID nullable
- size bigint
- mime_type text
- status pending | available | quarantined | deleted
- deleted_at timestamptz nullable
- created_by UUID
- created_at
- updated_at

唯一約束：

`workspace_id + parent_id + normalized_name`，僅對未刪除節點生效。

## upload_sessions

- id
- workspace_id
- parent_id
- target_name
- object_key
- s3_upload_id
- expected_size
- reserved_bytes
- part_size
- status
- expires_at
- created_by
- idempotency_key

## quota_ledgers

Append-only：

- workspace_id
- event_type reserve | commit | release | delete | restore
- bytes
- ref_type
- ref_id
- created_at
