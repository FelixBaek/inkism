# 외부 AI용 API와 MCP 도구

Inkism은 외부 AI 에이전트가 노트를 읽게 할 수 있습니다. 읽기만 되고, 이 컴퓨터 안에서만 열리며, 켜기 전에는 꺼져 있습니다. English: [agent-api.md](agent-api.md).

## 켜기

1. 설정에서 "외부 AI 연결"을 엽니다.
2. API를 켭니다.
3. 에이전트마다 토큰을 만듭니다. 토큰별로 읽을 폴더와 태그를 제한할 수 있습니다.
4. 토큰이 보일 때 복사해 둡니다. Inkism은 토큰의 해시만 보관하므로 다시 보여 줄 수 없습니다.

같은 화면에서 토큰을 회수하면 그 에이전트는 더 읽지 못합니다.

## 에이전트가 읽을 수 있는 것

API는 `http://127.0.0.1:47832/agent/v1`에서 열리고, `Authorization: Bearer <토큰>`이 붙은 `GET` 요청만 받습니다.

| 경로 | 돌려주는 것 |
|---|---|
| `/notes` | 노트 목록, 최신순 |
| `/search?q=<검색어>` | 전문 검색 결과 |
| `/notes/<id>` | 노트 하나: 일반 텍스트, Markdown 노트면 원문, 속성 |
| `/changes` | 커서 이후에 바뀐 노트, 오래된 순 |

목록에는 `limit`(1~100)과 `cursor`를 줄 수 있습니다. 한 쪽의 `next_cursor`를 넘기면 다음 쪽을 받습니다. 한 쪽의 노트 수는 `limit`보다 적을 수 있으니 `next_cursor`가 null이 될 때까지 이어서 읽습니다. `/changes`에서 `removed: true`인 항목은 그 토큰에 더는 보이지 않는 노트이므로 지웁니다.

지운 노트, 보관한 노트, 잠긴 노트는 돌려주지 않습니다. 토큰의 폴더·태그 범위 밖 노트도 마찬가지입니다. 웹 페이지에서 온 요청(`Origin` 헤더가 있는 요청)은 거절합니다.

```sh
curl -H "Authorization: Bearer $INKISM_AGENT_TOKEN" "http://127.0.0.1:47832/agent/v1/search?q=회의"
```

## MCP 도구

`inkism-agent-mcp`는 위 네 경로를 표준 입출력 MCP 도구 `list_notes`, `search_notes`, `get_note`, `list_changes`로 감쌉니다. API가 못 하는 일은 이 도구도 못 합니다.

소스에서 빌드합니다. 설치형 앱에는 아직 들어 있지 않습니다.

```sh
cargo build --release --manifest-path core/local-api/Cargo.toml --bin inkism-agent-mcp
```

MCP 클라이언트에 등록하고 토큰은 환경 변수로 줍니다.

```json
{
  "mcpServers": {
    "inkism": {
      "command": "C:/path/to/inkism-agent-mcp.exe",
      "env": { "INKISM_AGENT_TOKEN": "inkism_..." }
    }
  }
}
```

API 주소가 기본값과 다를 때만 `INKISM_AGENT_URL`을 줍니다. 에이전트가 일하는 동안 Inkism이 켜져 있고 API도 켜져 있어야 합니다.

## 노트를 읽는 다른 길

- 설정 › 백업의 Markdown 미러 폴더는 토큰 없이 `.md` 파일을 계속 맞춰 씁니다. 암호화되지 않습니다.
- 설정 › 백업에서 노트를 JSON 파일 하나로 내려받을 수도 있습니다.
