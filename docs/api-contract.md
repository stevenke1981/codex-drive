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

- `POST /pat`：需 access token；建立後只在本回應顯示一次 PAT 明文。
- `GET /pat`：需 access token；只回傳 prefix、scope、到期與撤銷狀態，絕不回傳明文或 hash。
- `DELETE /pat/{id}`：需 access token；立即撤銷 PAT。
- `POST /mcp`：需 PAT bearer token，body 為 `{ "tool": "drive.list", "arguments": {} }`。
- `GET /audit`：僅 workspace owner / admin，可讀取最近 100 筆稽核紀錄。

目前已可實際執行的 MCP tools：`drive.list`、`drive.search`、`drive.stat`、`drive.mkdir`。
`drive.read_text`、`drive.download_url`、`drive.upload_init`、`drive.upload_complete` 會在 S3 multipart 與檔案版本流程完成前回傳 `not_implemented`，不會偽造成功結果。

PAT scope 僅接受規格列出的 `drive.*` tool 名稱。若 PAT 設有 `folderBoundaryId`，所有 list、search、stat 與 mkdir 均以遞迴 parent_id 檢查是否在該資料夾樹內；跨邊界一律回傳 403。每次通過 PAT 驗證的 MCP 呼叫、PAT 建立／列出／撤銷都會寫入 `audit_events`。

資料 API 在啟用資料庫時必須設定至少 32 bytes 的 `JWT_ACCESS_SECRET` 與 `PAT_PEPPER`；不接受範例值。登入帳號連續五次失敗後會暫時封鎖 60 秒，成功登入會清除該帳號的失敗計數。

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
