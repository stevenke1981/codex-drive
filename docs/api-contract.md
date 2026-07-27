# API 合約摘要

Base path: `/api/v1`

## Auth

- `POST /auth/login`
- `POST /auth/refresh`
- `POST /auth/logout`
- `GET /me`

## Nodes

- `GET /nodes?parent_id=&cursor=&sort=&direction=&query=`
- `POST /folders`
- `PATCH /nodes/{id}`
- `POST /nodes/{id}/move`
- `POST /nodes/{id}/copy`
- `POST /nodes/batch`
- `DELETE /nodes/{id}`
- `POST /nodes/{id}/restore`
- `DELETE /trash/{id}/permanent`

## Uploads

- `POST /uploads`
- `POST /uploads/{id}/parts/sign`
- `POST /uploads/{id}/complete`
- `POST /uploads/{id}/abort`
- `GET /uploads/{id}`
- `GET /uploads/resumable`

## Download / Preview

- `POST /nodes/{id}/download-url`
- `POST /nodes/batch-download`
- `POST /nodes/{id}/preview-url`

## Shares

- `POST /shares`
- `GET /shares`
- `PATCH /shares/{id}`
- `DELETE /shares/{id}`
- `GET /public/shares/{token}`
- `POST /public/shares/{token}/unlock`

## MCP

- `POST /pat`
- `GET /pat`
- `DELETE /pat/{id}`
- `POST /mcp`

所有 mutation 支援 `Idempotency-Key`。
錯誤格式：

```json
{
  "error": {
    "code": "quota_exceeded",
    "message": "Workspace quota exceeded",
    "request_id": "..."
  }
}
```
