# Codex Drive 實作藍圖

## 範圍與切片順序

本產品使用 React 19 前端、Axum API、PostgreSQL metadata、Redis job/limit、MinIO S3 物件儲存與 Rust worker。所有資料存取均由 API 授權；瀏覽器只取得短效 presigned URL。依 `todos.md` 順序以可啟動的垂直切片交付，且每片都有單元與整合測試。

| 切片 | 新增責任單元 | 主要驗證 |
| --- | --- | --- |
| P0 基礎 | `App`、`DriveLayout`、`ApiState`、`health` | build、健康檢查、桌機/375px 視覺測試 |
| P1 metadata | `AuthService`、`NodeRepository`、`FolderService`、`RbacLayer` | migration、授權、cursor 列表 |
| P2 uploads | `UploadService`、`S3Store`、`UploadQueueStore`、`QuotaService`、掃描隔離 | multipart、續傳、取消、逐片校驗、掃描後開放 |
| P3 delivery | `PreviewService`、`ShareService`、`DownloadService`、worker jobs | URL/Range、分享限制、版本與掃描 |
| P4 hardening | `PatService`、`McpRouter`、`AuditService`、`RateLimitLayer` | scope、跨 workspace、CSRF 與審計 |

## 類別與函式清單

| 單元 | 狀態 | 單一責任 | 輸入 / 輸出 | 依賴 |
| --- | --- | --- | --- | --- |
| `App` | 修改既有 | 管理路由、版面與前端資料狀態 | UI event -> state / request | `DriveApi`、`UploadQueueStore` |
| `DriveApi` | 新增 | 封裝 access token、CSRF 與 `/api/v1` 呼叫 | typed request -> typed response/error | Fetch API |
| `UploadQueueStore` | 新增 | IndexedDB 任務持久化與併發排程 | file/session -> queue state | `DriveApi`、Web Crypto |
| `health` | 修改既有 | 回傳不含秘密的服務健康狀態 | request -> JSON health | `AppState` |
| `ApiState` | 新增 | 注入 DB、Redis、S3、設定與 clock | config -> shared state | SQLx、Redis、S3 client |
| `AuthService` | 新增 | 密碼、session、refresh、CSRF 與 RBAC 原則 | credentials/token -> actor/session | Argon2id、DB、Redis |
| `NodeRepository` | 新增 | 節點樹、唯一名稱與 cursor query | actor/query -> nodes | PostgreSQL |
| `FolderService` | 新增 | 建立、rename、move、copy、trash/restore | command -> node | `NodeRepository`、`AuditService` |
| `QuotaService` | 新增 | append-only reserve/commit/release | bytes/ref -> ledger result | PostgreSQL transaction |
| `S3Store` | 新增 | multipart、presign、complete/abort、range URLs | object/session -> S3 result | MinIO/S3 |
| `UploadService` | 新增 | 將授權、quota、S3 與 metadata 組成可冪等上傳流程 | upload command -> upload session | `QuotaService`、`S3Store` |
| `ShareService` | 新增 | 建立、驗證、撤銷密碼保護分享 | share input -> public view | DB、rate limiter |
| `Worker` jobs | 修改既有 | 取用 Redis jobs 執行掃描與各類清理 | job -> persisted status | Redis、ClamAV、DB、S3 |
| `PatService` / `McpRouter` | 新增 | 雜湊 PAT、scope/folder boundary、唯讀 MCP | PAT/tool input -> audited result | `NodeRepository`、`AuditService` |
| `AuditService` | 新增 | 不可變關鍵操作紀錄 | actor/action/resource -> audit event | PostgreSQL |

### 關鍵契約與例外

- 所有 mutation 需 `Idempotency-Key`；同 key 的完成結果可安全重放。
- 節點名稱在 NFC Unicode 正規化與 Unicode case-fold 後比較；用 `COALESCE(parent_id, root sentinel)` 的 partial unique index 保護根資料夾同名。移動必須偵測循環，還原/複製的衝突由明確策略處理，不以路徑字串授權。
- `quota_ledgers` 維持 append-only，但預留在同一資料庫 transaction 內以 workspace quota row lock 或條件式更新保證 `used + reserved <= quota`。S3 完成與 metadata commit 以 outbox/補償流程收斂。
- 上傳 session 僅允許 `pending -> uploading -> completing -> pending_scan -> available` 與可冪等的 `aborted`、`expired` 轉換。每個 presigned URL 綁定 session、part number、預期長度與有效期；每片保存 checksum，完成時以 manifest 與伺服器計算/儲存的全檔 SHA-256 驗證，絕不信任用戶端自報 hash。
- 檔案在 ClamAV 通過前維持 `pending_scan`，禁止下載、預覽、分享及 MCP URL。worker 任務採 Redis consumer group、pending reclaim、DLQ 與冪等 job key。
- CSRF、cookie/CORS policy、rate limit、secure headers、audit middleware 與 secrets fail-fast 隨 auth/upload 切片完成，不延後至 Phase 7；分享密碼用慢雜湊且依 token/IP 限流。
- API schema 會在 handler 實作前以 request/response type 定義，cursor 採穩定排序 key 加 ID tie-breaker；MCP 採 bearer PAT 的 JSON-RPC transport，所有 tool call 寫入 audit event。
- 每個公開/認證 handler 統一輸出 API 合約的錯誤格式，且拒絕越 workspace 與越 scope 存取。

## 知識圖譜

```mermaid
flowchart TD
  Web["React App"] --> Api["Axum Router"]
  Web --> Queue["UploadQueueStore"]
  Queue --> Upload["UploadService"]
  Api --> Auth["AuthService / RBAC"]
  Api --> Folder["FolderService"]
  Api --> Upload
  Api --> Share["ShareService"]
  Api --> Mcp["McpRouter / PatService"]
  Folder --> Nodes["NodeRepository"]
  Upload --> Quota["QuotaService"]
  Upload --> S3["S3Store"]
  Nodes --> Pg[(PostgreSQL)]
  Quota --> Pg
  Auth --> Pg
  Api --> Audit["AuditService"]
  Audit --> Pg
  Worker["Rust Worker"] --> Redis[(Redis Streams)]
  Worker --> Pg
  Worker --> S3
  Worker --> Clam["ClamAV"]
```

## 實作前檢查

- `pre_blueprint_hook` 已盤點 starter：React `App`/`Sidebar`/`UploadQueue`、API `health`、worker entry point、Compose 基礎服務。
- `on_reference_detected_hook`：既有前端與 Rust entry point 會在相應切片修改前逐檔閱讀；目前沒有可復用的 domain service 或 API model。
- `pre_implementation_hook`：每個切片先新增/調整其測試，再執行該切片最小命令；通過後才更新 `todos.md`。

## P0 App shell 函式規格

### `App`

**目的**：維護 mobile drawer、帳號選單、語言與主題狀態，並將可存取的控制傳給 layout。
**輸入**：使用者 click、鍵盤 Escape。
**輸出**：可操作的 Drive shell DOM。
**例外**：沒有後端資料時顯示明確 loading/empty state，不偽造成功資料。
**依賴**：React state、`DriveLayout`。
**測試**：開關抽屜、Escape 關閉且焦點返回、切換 theme/locale。

### `DriveLayout`

**目的**：以桌機固定側欄或手機 dialog drawer 呈現一致導覽。
**輸入**：navigation action、`isMenuOpen`、close callback。
**輸出**：有語意名稱、44px 觸控目標、無頁面水平溢出的 layout。
**例外**：抽屜開啟時阻擋背景操作；不提供只有 hover 才能執行的動作。
**依賴**：Lucide icons、CSS media rules。
**測試**：My Drive/Trash/MCP 在桌機與手機皆可到達，所有 icon button 有 accessible name。

### `FileList`

**目的**：用同一份 API node collection 呈現可存取的 list/grid 與 empty state，不內建展示假資料。
**輸入**：`items`、`viewMode`、loading/error state。
**輸出**：語意表格或 grid cards。
**例外**：資料不存在顯示 empty state；載入或 API 錯誤應與 empty 區別。
**依賴**：React、`DriveNode` contract。
**測試**：切換模式、list 欄位、空清單與可辨識名稱。
