# 產品規格：Codex Drive

## 1. 產品定位

Codex Drive 是一套深色介面的自架式雲端檔案管理系統，外觀與資訊架構參考 `reference/source-screenshot.jpg`，但需實作為真正可用的產品。

## 2. 參考畫面結構

### 左側導覽列

- 品牌標誌與 Codex Drive
- New folder
- My Drive
- Trash
- Codex MCP
- Storage
- 已使用容量
- 方案容量
- 版權資訊
- Buy me a coffee 外部連結，可由環境變數關閉

### 頂部工具列

- 全域搜尋
- 語言切換
- 主題切換
- 使用者頭像、名稱、Email
- 登出

### 主內容

- 小型安全狀態提示：ChatGPT Protected
- 標題：My Drive
- 麵包屑
- List / Grid 切換
- New folder
- Upload folder
- Upload files
- 容量提示條
- 檔案表格
- Checkbox 多選
- 欄位：Name、Type、Size、Uploaded、Modified
- 每列快捷操作
- 分頁、每頁筆數

### 上傳佇列

- 浮動面板
- 總進度
- 同時上傳數
- 單檔進度
- 暫停、繼續、取消、重試
- 成功／失敗狀態
- 收合與展開
- 關閉已完成項目

## 3. 功能需求

### 3.1 身分驗證

- Email + 密碼登入
- Argon2id 密碼雜湊
- 短效 access token
- HttpOnly Secure refresh cookie
- CSRF 防護
- 登出與撤銷 session
- 首次啟動建立管理員
- RBAC：owner、admin、member、viewer

### 3.2 檔案與資料夾

- 建立資料夾
- 重新命名
- 移動
- 複製
- 軟刪除
- 垃圾桶還原
- 永久刪除
- 批次操作
- 檔名衝突策略：詢問、覆蓋、保留兩者、略過
- 同一資料夾名稱唯一性以資料庫約束保護
- 路徑不得由字串直接推導權限，使用 parent_id 樹狀結構

### 3.3 上傳

- 一般上傳
- 拖放上傳
- 資料夾上傳
- S3 multipart upload
- 每片預設 8 MiB，可設定
- 同時上傳數預設 3
- 暫停、繼續、取消
- 斷線續傳
- 指數退避重試
- SHA‑256 完整性驗證
- 瀏覽器重新整理後可從 IndexedDB 恢復任務
- API 只簽發短效 presigned URL
- 完成 multipart 後由伺服器驗證 parts 與 metadata
- 失敗 upload session 定期清理

### 3.4 下載

- 單檔下載
- 批次下載打包 ZIP
- Range request
- 限時簽名下載 URL
- 下載權限與審計
- 可設定分享連結禁止下載

### 3.5 預覽

- 圖片
- MP4/WebM
- MP3/WAV
- 純文字與程式碼
- PDF
- 未支援格式顯示資訊面板
- 大檔預覽設定上限
- 預覽 URL 短效簽名

### 3.6 搜尋與排序

- 依檔名搜尋
- 目前資料夾或全域
- 檔案類型篩選
- 修改日期篩選
- 大小篩選
- Name / Type / Size / Uploaded / Modified 排序
- 伺服器端游標分頁

### 3.7 分享

- 建立分享連結
- 設定到期時間
- 可選密碼
- 可禁止下載
- 可撤銷
- 分享連結存取紀錄
- 防暴力破解與速率限制

### 3.8 容量與配額

- 使用者與工作區配額
- 上傳前預留容量
- 完成後正式扣除
- 取消或失敗釋放預留
- 顯示 used / reserved / quota
- 管理員可調整配額

### 3.9 版本紀錄

- 覆蓋檔案時建立新版本
- 可查看、下載、還原舊版本
- 可設定保留數與保留天數
- Worker 定期清理

### 3.10 Codex MCP

提供唯讀預設的 MCP Server：

- `drive.list`
- `drive.search`
- `drive.stat`
- `drive.read_text`
- `drive.download_url`
- `drive.upload_init`，需明確授權
- `drive.upload_complete`，需明確授權
- `drive.mkdir`，需明確授權

安全規則：

- 使用個人存取 Token
- Token 只顯示一次，資料庫儲存 hash
- scope 限制
- 可設定資料夾邊界
- 每次工具呼叫寫入審計日誌
- 預設拒絕刪除與永久刪除
- 支援撤銷與到期時間

## 4. 非功能需求

- WCAG 2.2 AA
- 支援 Chrome、Edge、Firefox 最新兩版
- 375px 手機寬度不得橫向溢出
- 10,000 筆檔案列表仍維持流暢
- 5 GB 單檔上傳可中斷續傳
- API P95 目標 300ms，不含檔案傳輸
- 所有時間以 UTC 儲存
- 介面至少支援繁中與英文
- 關鍵操作具審計紀錄
- 所有服務提供 health endpoint
