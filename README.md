# Codex Drive — 完整開發包

本開發包用來指派 **GPT‑5.3 Codex Spark** 複刻參考圖片中的雲端硬碟介面，並完成可部署、可測試、可擴充的完整產品。

## 目標

建立一套自架式雲端硬碟，核心功能包括：

- 帳號登入、登出、權限與工作區
- 我的雲端硬碟
- 新增資料夾
- 多檔案與整個資料夾上傳
- 大檔分片、暫停、繼續、取消、失敗重試
- 上傳佇列與進度面板
- 檔案列表／網格切換
- 搜尋、排序、分頁
- 重新命名、移動、複製、下載、刪除
- 垃圾桶、還原、永久刪除
- 容量統計與配額
- 圖片、影片、音訊、文字、PDF 預覽
- 分享連結、到期時間、密碼、下載限制
- 版本紀錄與檔案雜湊
- Codex MCP 安全存取層
- 審計日誌、惡意檔案掃描與速率限制
- 響應式桌面與手機介面
- Docker Compose 一鍵啟動

## 建議技術棧

- Web：React 19、TypeScript、Vite、TanStack Query、Zustand、React Router
- UI：Tailwind CSS、Radix UI、Lucide Icons
- API：Rust、Axum、SQLx、Tokio
- Worker：Rust、Tokio、Redis Streams
- Database：PostgreSQL
- Object Storage：S3 相容儲存（開發環境 MinIO）
- Cache / Queue：Redis
- Reverse Proxy：Nginx
- Antivirus：ClamAV
- Testing：Vitest、Playwright、cargo test
- Observability：OpenTelemetry、Prometheus metrics、structured tracing

## 開始方式

1. 先讀 `AGENTS.md`
2. 再讀 `spec.md`
3. 依 `plan.md` 與 `todos.md` 實作
4. 每完成一個階段更新 `todos.md`
5. 執行 `test.md` 中的驗收流程
6. 最終填寫 `final.md`

## 本機啟動

```powershell
Copy-Item .env.example .env
docker compose up -d postgres redis minio clamav
npm install
npm run dev
```

API 與 Worker 完成後：

```powershell
cargo run -p codex-drive-api
cargo run -p codex-drive-worker
```

## WSLC API 映像

本專案可使用 WSL Containers（WSLC Public Preview）建立並驗證 API 映像。這個流程只驗證 API 單一服務；PostgreSQL、Redis、MinIO 與 ClamAV 的完整整合仍由 `docker-compose.yml` 定義，需在支援 Compose 的執行環境驗收。

```powershell
wslc version
wslc run --rm hello-world
wslc build -f Containerfile -t codex-drive-api:dev .
wslc run -d --rm -p 18080:8080 --name codex-drive-api-smoke codex-drive-api:dev
curl.exe --fail http://localhost:18080/api/v1/health
wslc logs codex-drive-api-smoke
wslc inspect codex-drive-api-smoke
wslc exec codex-drive-api-smoke uname
wslc stop codex-drive-api-smoke
```

`Containerfile` 與 `.containerignore` 不會將 `.env`、憑證、私鑰、`node_modules` 或 `target` 納入 build context。測試容器停止後會自動移除；映像 `codex-drive-api:dev` 會保留。

## 驗收底線

- 不得只做靜態 UI
- 所有按鈕都必須有實際行為
- 上傳必須支援中斷續傳
- 權限檢查必須在伺服器端執行
- 不得將 S3 金鑰送到瀏覽器
- 必須完成桌面與手機版驗證
- 必須執行 lint、typecheck、unit、integration、e2e
