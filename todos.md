# Todos

> Codex 每完成一項後，將 `[ ]` 改成 `[x]`，並在下方附測試證據。

## P0

- [x] Monorepo 可安裝與建置
- [x] Web app shell 與參考圖一致
- [x] 深色主題與 responsive layout
- [x] 檔案列表與 grid view
- [x] 上傳佇列 UI
- [x] API health endpoint
- [ ] Docker Compose 基礎服務

## P1

- [ ] Database migrations
- [ ] Auth login / refresh / logout
- [ ] Workspace RBAC
- [ ] Folder CRUD
- [ ] File metadata list / search / sort / pagination
- [ ] Rename / move / copy
- [ ] Soft delete / trash / restore

## P2

- [ ] Multipart upload init
- [ ] Presigned part URLs
- [ ] Upload pause / resume / retry / cancel
- [ ] IndexedDB persistence
- [ ] Quota reservation
- [ ] Complete / abort upload
- [ ] Hash verification
- [ ] Folder upload
- [ ] Drag and drop

## P3

- [ ] Download
- [ ] Batch ZIP
- [ ] Preview
- [ ] Share links
- [ ] File versions
- [ ] ClamAV scan
- [ ] Worker cleanup tasks

## P4

- [x] MCP PAT management
- [ ] MCP tools
- [x] MCP scopes and folder boundary
- [x] Audit logs
- [ ] Admin quota UI
- [ ] i18n
- [ ] Accessibility
- [ ] Observability

## QA

- [ ] Lint
- [ ] Typecheck
- [ ] Web unit tests
- [ ] API unit tests
- [ ] Integration tests
- [ ] Playwright desktop
- [ ] Playwright mobile
- [ ] Interrupted upload test
- [ ] Authorization matrix test
- [ ] Security checklist
- [ ] Docker smoke test

## 測試證據

- 2026-07-27：`npm install` 已產生 workspace `package-lock.json`；`cargo check --workspace --all-targets` 通過；`npm run build` 通過（Vite production build）。
- 2026-07-27：App shell 已完成桌機側欄、頂欄、帳號選單、語言/主題切換，以及 375px 可操作的導覽抽屜與 Escape 關閉/焦點返回；`npm --workspace apps/web run typecheck`、`test`（3 tests）與 `build` 均通過。
- 2026-07-27：`FileList` 已提供不含假資料的 list/grid 呈現契約與 empty state；`typecheck`、Vitest（4 tests）與 production build 均通過。
- 2026-07-27：`UploadQueue` 已提供總進度、單檔狀態、暫停／續傳／取消／重試／清除完成項目的可測試 UI；`typecheck`、Vitest（6 tests）與 production build 均通過。P2 將接入實際 multipart session。
- 2026-07-27：API 提供 `/health` 與 `/api/v1/health`；`cargo fmt --all -- --check`、`cargo test -p codex-drive-api`（1 test）與 `cargo build -p codex-drive-api` 均通過。
- 2026-07-27：審查修正後，手機抽屜具 initial focus、Tab focus trap 與背景 inert；`FileList` 具 loading/error/list/grid 測試，`UploadQueue` 具收合測試。`npm --workspace apps/web run typecheck`、Vitest（9 tests）、`cargo fmt --all -- --check` 與 `cargo check --workspace --all-targets` 均通過。
- 2026-07-27：WSLC 2.9.4.0 最小 `hello-world` 成功；以 `Containerfile` 建置 `codex-drive-api:dev` 成功，獨立 smoke 容器在 `127.0.0.1:18080` 回傳 `/api/v1/health`，日誌、inspect 與 `uname` 均正常；測試容器已停止並自動移除，映像保留。
- 2026-07-27：以 WSLC 進行 Compose 等效多服務驗收：具名 bridge network 上的 PostgreSQL、Redis、MinIO 與 ClamAV 皆達 healthy；`pg_isready`、`redis-cli ping`、MinIO live probe、`clamdscan --ping 3` 均成功，並用 MinIO MC 建立 `codex-drive` bucket。四個 smoke 容器已停止並自動移除；測試 network 與 volumes 保留，未執行 prune。Docker Compose CLI 實測仍待支援 Compose 的環境。
- 2026-07-27：新增 PostgreSQL migration（identity、workspace membership、nodes、file versions、PAT 與 audit events），以隔離 PostgreSQL 套用成功並確認五張核心資料表。MCP PAT 實作只顯示一次明文、SHA-256 pepper hash、到期／撤銷與角色限制；PAT scope、遞迴資料夾邊界、`audit_events` 均由 API 後端強制。資料庫同時禁止跨工作區的節點／PAT 邊界參照與刪除 PAT 邊界資料夾，PAT 建立／撤銷與稽核為單一交易；資料 API 要求至少 32 bytes secret，登入連續五次失敗會封鎖 60 秒。`TEST_DATABASE_URL` 僅接受專用 `codex_drive_test*` 資料庫；其真實 PostgreSQL 整合測試驗證登入、PAT 建立、MCP mkdir/list、跨邊界 stat 拒絕、邊界刪除拒絕、稽核讀取、撤銷後拒絕與登入節流（1 passed）。儲存型 MCP tools 仍待 P2/P3 真實 S3 流程，未標示完成。
