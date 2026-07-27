# 系統架構

```text
Browser
  │ HTTPS
  ▼
Nginx
  ├── /              React static assets
  ├── /api/*         Axum API
  ├── /mcp/*         MCP endpoint
  └── signed URL ──► S3 / MinIO

Axum API
  ├── PostgreSQL
  ├── Redis
  ├── S3 compatible storage
  └── Redis Streams jobs

Worker
  ├── ClamAV
  ├── thumbnails
  ├── ZIP export
  ├── stale multipart cleanup
  ├── trash retention cleanup
  └── version retention cleanup
```

## 原則

- Metadata 與 object storage 分離
- Browser 不持有 S3 credentials
- ACL 由 API 驗證
- 實際物件 key 使用不可猜 UUID
- 顯示路徑不等於 object key
- 所有 destructive operation 使用 idempotency key
- 上傳完成必須在 transaction 中確認 quota、metadata 與 multipart 狀態
