# MCP server `lb-mcp`

`lb-mcp` lets an AI assistant use Luzarix Browser through the [Model Context Protocol](https://modelcontextprotocol.io):
it speaks MCP on stdio and turns each tool call into calls of the service API `lba/1` ([`api.md`](../reference/api.md)).
It holds no state of its own: the profiles, their sessions and the pages are the service's.

## Setup

An MCP client starts the server as a program; the service `lbd` is started on demand.

```json
{
  "mcpServers": {
    "luzarix-browser": { "command": "lb-mcp" }
  }
}
```

- `lb-mcp` is installed next to `lbd` and `lbctl`; use the full path when it is not on the PATH.
- `LB_API_ENDPOINT` names another service endpoint; `LB_LBD` the `lbd` to start; `LB_MCP_NO_START=1` makes `lb-mcp`
  fail instead of starting a service.
- Protocol revisions `2025-06-18`, `2025-03-26` and `2024-11-05`; transport: stdio, one JSON message per line.

## Tools

| Tool | Arguments | What it does |
|---|---|---|
| `list_profiles` | `search?`, `status?` | One line per profile: name, status, id |
| `create_profile` | `name`, `proxy?`, `tor?`, `tor_country?` | Creates a profile that goes to the internet directly, through a proxy or through Tor |
| `change_exit` | `profile` | Another address in the same country for a running profile that goes through Tor |
| `start_profile` | `profile`, `wait_seconds?` | Starts the profile and waits until its browser runs |
| `stop_profile` | `profile`, `force?` | Stops it; its cookies and sessions are saved. `force` for a profile another program created |
| `open_page` | `profile`, `url` | Opens the address in a new tab and waits for the load |
| `page_snapshot` | `profile`, `page?` | The page as text: one line per actionable element with its `ref`, role and name |
| `click` | `profile`, `ref`, `page?` | Scrolls the element into view, moves the pointer to it and clicks (native input) |
| `type_text` | `profile`, `ref`, `text`, `clear?`, `page?` | Types into the element like a person (native input) |
| `screenshot` | `profile`, `page?`, `full_page?`, `marks?` | A picture of the page; `marks`: the window with boxes that carry the `ref`s of what can be clicked |

A profile is named by its name or id. Take a `page_snapshot` before acting on a page and again after the page changed:
a `ref` such as `f0:n12` names a node of that snapshot's document.

A tool that fails answers with `isError` and a text that starts with the error kind of the API (`not_found`,
`force_required`, `proxy_failed`, `not_actionable`, …, see [`api.md`](../reference/api.md)), so the model can act on it.
