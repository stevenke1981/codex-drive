# 可直接貼給 GPT‑5.3 Codex Spark 的任務提示詞

你現在負責完成 Codex Drive。請先完整讀取：

1. `AGENTS.md`
2. `spec.md`
3. `docs/feature-matrix.md`
4. `docs/architecture/system.md`
5. `docs/architecture/data-model.md`
6. `docs/api-contract.md`
7. `plan.md`
8. `todos.md`
9. `test.md`

參考畫面位於 `reference/source-screenshot.jpg`。

請從 `todos.md` 第一個未完成項目開始，採用短迭代持續實作。每次完成一個垂直切片後：

- 執行相關測試
- 修復失敗
- 更新 `todos.md`
- 保留可啟動狀態
- 接著處理下一項

禁止只做靜態 UI、假上傳進度或 localStorage 假後端。所有核心功能必須接真實 API、PostgreSQL、Redis 與 S3 相容儲存。權限必須在 API 端檢查。

除刪除專案外檔案、破壞性刪除指令、`git push --force`、正式環境寫入與密鑰操作外，其餘必要操作可直接執行，不要逐步詢問。

持續工作，直到：

- 全部 todos 完成
- lint、typecheck、unit、integration、e2e 全部通過
- Docker Compose 可啟動
- 桌面與手機版驗收通過
- `final.md` 填寫完成
