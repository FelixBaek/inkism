# Agent API and MCP tool

Inkism can let an external AI agent read your notes. Access is read-only, stays on this computer, and is off until you turn it on. 한국어: [agent-api.ko.md](agent-api.ko.md).

## Turn it on

1. Open Settings, then External AI.
2. Turn the API on.
3. Create a token for each agent. You can limit a token to chosen folders and tags.
4. Copy the token when it is shown. Inkism keeps only its hash, so it cannot show the token again.

Revoke a token on the same screen to cut that agent off.

## What an agent can read

The API listens on `http://127.0.0.1:47832/agent/v1` and accepts only `GET` with `Authorization: Bearer <token>`.

| Path | Returns |
|---|---|
| `/notes` | Notes, newest first |
| `/search?q=<words>` | Full-text search results |
| `/notes/<id>` | One note: plain text, the Markdown source when the note is Markdown, and properties |
| `/changes` | Notes changed after a cursor, oldest first |

Lists take `limit` (1 to 100) and `cursor`. Pass the `next_cursor` from one page to get the next. A page can hold fewer notes than `limit`, so keep going until `next_cursor` is null. In `/changes`, an item with `removed: true` is no longer visible to the token and should be dropped.

Trashed, archived and locked notes are never returned, and neither are notes outside the token's folders and tags. Requests from a web page (any `Origin` header) are refused.

```sh
curl -H "Authorization: Bearer $INKISM_AGENT_TOKEN" "http://127.0.0.1:47832/agent/v1/search?q=meeting"
```

## MCP tool

`inkism-agent-mcp` wraps the four paths above as MCP tools over stdio: `list_notes`, `search_notes`, `get_note` and `list_changes`. It can do nothing the API cannot.

Build it from source. It is not part of the installed app yet.

```sh
cargo build --release --manifest-path core/local-api/Cargo.toml --bin inkism-agent-mcp
```

Register it with your MCP client, giving the token in the environment:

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

Set `INKISM_AGENT_URL` only if the API is not at the default address. Inkism must be running with the API turned on while the agent works.

## Other ways to read notes

- The Markdown mirror folder (Settings, then Backup) keeps plain `.md` files current without a token. It is not encrypted.
- Settings, then Backup, also downloads the notes as one JSON file.
