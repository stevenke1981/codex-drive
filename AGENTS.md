# AGENTS.md — GPT‑5.3 Codex Spark 執行規則

## 任務角色

你是本專案的主實作者。請持續工作直到產品可啟動、可測試、可操作，不要只產生規格或範例畫面。

## 執行順序

1. 讀取 `spec.md`
2. 讀取 `docs/feature-matrix.md`
3. 讀取 `plan.md`
4. 依 `todos.md` 從第一個未完成項目開始
5. 實作、測試、修正
6. 更新 `todos.md`
7. 重複直到全部完成
8. 執行 `test.md`
9. 將結果寫入 `final.md`

## Spark 最佳化策略

GPT‑5.3 Codex Spark 適合快速、短迭代。每次只處理一個明確工作包：

- 一次最多修改 3–7 個高度相關檔案
- 每次修改後立即執行最小必要測試
- 禁止一次重寫整個專案
- 優先完成垂直切片：UI → API → DB → 測試
- 所有未完成事項都寫回 `todos.md`
- 遇到失敗先縮小測試範圍，再修復根因
- 不以 mock 取代核心功能
- 可以使用 seed data，但正式流程必須連接真正 API

## 自動執行權限

以下操作可直接執行：

- 讀寫專案檔案
- npm / cargo 安裝、建置、測試
- Docker Compose 啟停
- 資料庫 migration
- Playwright 測試
- 建立本地測試檔
- 格式化與 lint

以下操作必須停止並詢問：

- 刪除專案外部檔案
- `rm -rf`、`del`、`rmdir` 等破壞性刪除
- `git push --force`
- 修改使用者真實雲端帳號或正式環境
- 寫入真實付費服務
- 暴露或提交密鑰

## 不可接受的完成方式

- 只建立漂亮畫面，按鈕無作用
- 上傳只是前端假進度
- 使用 localStorage 模擬全部後端
- 權限只在前端判斷
- 垃圾桶直接刪除物件
- 不處理重複檔名、並發、取消、重試
- 沒有 migration
- 沒有測試
- 沒有錯誤狀態與 loading 狀態
- 沒有行動版

## 完成定義

全部達成才可標記完成：

- `npm run lint`
- `npm run typecheck`
- `npm run test`
- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `npm run e2e`
- Docker Compose 全服務健康
- 主要流程錄入 `final.md`
