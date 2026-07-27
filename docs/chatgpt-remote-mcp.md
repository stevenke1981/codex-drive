# ChatGPT 網頁版 Remote MCP 設定

Codex Drive 現在提供標準 MCP Streamable HTTP 相容端點：

```text
https://你的網域/mcp
```

支援：

- JSON-RPC 2.0
- `initialize`
- `notifications/initialized`
- `ping`
- `tools/list`
- `tools/call`
- MCP `2025-11-25`、`2025-06-18`、`2025-03-26`
- 結構化工具輸出與安全 annotations
- 既有 PAT scope、工作區與資料夾邊界檢查

目前公開工具：

| MCP 工具 | 既有內部工具 | 類型 |
|---|---|---|
| `drive_list` | `drive.list` | 唯讀 |
| `drive_search` | `drive.search` | 唯讀 |
| `drive_stat` | `drive.stat` | 唯讀 |
| `drive_mkdir` | `drive.mkdir` | 寫入 |

## 驗證

工具呼叫使用既有 Codex Drive PAT：

```http
Authorization: Bearer <codex-drive-pat>
```

請只核發必要 scope，並優先設定 `folderBoundaryId`。PAT 只會在建立時顯示一次。

## ChatGPT 設定

1. 將 Codex Drive 部署到具有有效 TLS 憑證的公開 HTTPS 網域。
2. 確認 PostgreSQL 已設定；health-only 模式不會掛載 `/mcp`。
3. 在 ChatGPT 網頁版開啟「設定 → Apps → 進階設定 → Developer mode」。
4. 建立自訂 MCP App，端點填入 `https://你的網域/mcp`。
5. 設定 Bearer Token 驗證並貼上 PAT；若介面只提供 OAuth，需先完成 OAuth 2.1 授權伺服器整合。
6. 執行工具掃描，確認列出四個工具。

## curl 掃描測試

```bash
curl -sS https://你的網域/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"curl","version":"1"}}}'

curl -sS https://你的網域/mcp \
  -H 'Content-Type: application/json' \
  -H 'MCP-Protocol-Version: 2025-11-25' \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}'
```

## 尚未完成

目前是 PAT Bearer 驗證橋接版。若要讓 ChatGPT 使用標準 OAuth 自動登入、更新 access token 與 refresh token，下一階段需加入：

- OAuth 2.1 Authorization Server Metadata
- Protected Resource Metadata
- Authorization Code + PKCE
- Dynamic Client Registration（視 ChatGPT 設定需求）
- `offline_access` 與 refresh token
- token revocation

在 OAuth 完成前，不要把無驗證的 `/mcp` 公開到網際網路。
