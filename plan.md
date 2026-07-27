# 實作計畫

## Phase 0 — 基礎與設計系統

- 建立 monorepo
- 建立 React Web、Rust API、Rust Worker
- 建立共用 contracts
- 建立深色主題 tokens
- 複刻左側導覽、頂部工具列、檔案表格、上傳佇列
- 建立 Storybook 或元件展示頁

## Phase 1 — 身分、工作區與資料庫

- PostgreSQL migrations
- 使用者、工作區、成員、session
- 登入／登出／refresh
- RBAC middleware
- Seed 管理員

## Phase 2 — 資料夾與檔案 metadata

- 建立資料夾
- 列表、麵包屑、排序、分頁
- rename、move、copy
- 批次操作
- 樂觀更新與錯誤回滾

## Phase 3 — 儲存與上傳

- S3 abstraction
- MinIO 開發設定
- multipart init/sign/complete/abort
- IndexedDB upload persistence
- pause/resume/retry/cancel
- upload queue UI
- quota reservation
- SHA‑256 驗證

## Phase 4 — 下載、預覽與分享

- presigned download
- Range request
- preview modal
- share links
- password and expiration
- ZIP export job

## Phase 5 — 垃圾桶、版本與 Worker

- 軟刪除與還原
- 永久刪除
- 版本清理
- 未完成 multipart 清理
- ClamAV 掃描
- thumbnail / metadata 任務

## Phase 6 — Codex MCP

- MCP server transport
- PAT 管理
- scopes
- folder boundary
- audit
- read-only default

## Phase 7 — 管理、安全、可觀測性

- 配額管理
- 審計檢視
- rate limit
- CSP、CSRF、secure headers
- OpenTelemetry
- metrics
- backup / restore scripts

## Phase 8 — 驗收與部署

- Unit / integration / e2e
- 負載與上傳中斷測試
- 手機版
- Docker images
- Nginx TLS 範例
- 文件與 final report
