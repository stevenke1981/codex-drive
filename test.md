# 測試與驗收

## 必跑命令

```powershell
npm ci
npm run lint
npm run typecheck
npm run test
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
docker compose up -d
npm run e2e
```

## 核心 E2E

1. 登入
2. 建立資料夾
3. 進入資料夾
4. 上傳三個檔案
5. 暫停其中一個
6. 重新整理頁面
7. 繼續上傳
8. 取消另一個
9. 重試模擬失敗檔案
10. 預覽圖片與影片
11. 重新命名
12. 移動
13. 建立分享連結
14. 進垃圾桶
15. 還原
16. 永久刪除
17. 驗證容量正確
18. 驗證 viewer 不可上傳
19. 驗證 MCP token 只能讀授權資料夾
20. 驗證手機版可操作

## 安全測試

- Path traversal
- 越權讀取
- 越權寫入
- 跨 workspace 存取
- Share password brute force rate limit
- 惡意檔名
- XSS in filename
- CSRF
- Expired token
- Revoked PAT
- Upload part spoofing
- Quota race condition
- ZIP bomb policy
