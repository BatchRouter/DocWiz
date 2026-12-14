## Install {#install}

Install McpWiz and the command-line backends you intend to use. For the first query below, install [SearchWiz](../searchwiz/#install).

**Windows x64 and ARM64.** If Scoop is installed, run `scoop install https://raw.githubusercontent.com/BatchRouter/StartWiz/main/bucket/mcpwiz.json`. Or extract the verified ZIP and use the absolute path to `mcpwiz.exe` in your client.

**macOS 12+ and glibc Linux.** Download [install.sh](https://github.com/BatchRouter/McpWiz/releases/download/v0.1.1/install.sh) and verify it against the release manifest. Run `sh ./install.sh v0.1.1` and ensure `${XDG_BIN_HOME:-$HOME/.local/bin}` is on PATH. The Linux releases require glibc 2.35 or later.

Run `mcpwiz --version` after installation. For Claude Desktop, double-click the MCP Bundle from the release and choose the workspace folder.

{{packages}}

## Quick start {#quick-start}

With Codex CLI, run these commands to create a demo workspace and configure a local MCP server. Make sure the SearchWiz CLI is available to the client.

**PowerShell**

```powershell
$demo = Join-Path $env:USERPROFILE 'mcpwiz-demo'
$notes = New-Item -ItemType Directory -Force (Join-Path $demo 'notes')
Set-Content -Path (Join-Path $notes.FullName 'meeting-notes.txt') -Value 'Review project scope'
codex mcp add mcpwiz -- (Get-Command mcpwiz).Source --root $demo
codex mcp list
```

**macOS and Linux**

```sh
mkdir -p "$HOME/mcpwiz-demo/notes"
printf '%s\n' 'Review project scope' > "$HOME/mcpwiz-demo/notes/meeting-notes.txt"
codex mcp add mcpwiz -- "$(command -v mcpwiz)" --root "$HOME/mcpwiz-demo"
codex mcp list
```

Open a new client session and ask it to find filenames containing `meeting-notes`. A read-only `searchwiz_search` call returns `notes/meeting-notes.txt`. [Client setup and manual configuration](https://github.com/BatchRouter/McpWiz/blob/main/docs/clients.md)

## Recipes {#recipes}

### Check which backends are available {#backend-status}

Call `wiz_status` with `{}` in your client. It shows available native executables plus whether writes are enabled. If a tool is installed outside the client process's PATH, use an executable override found in `mcpwiz --help`.

### Copy and archive a workspace folder {#workspace-copy-archive}

To allow workspace writes, register with `--allow-write` after `--root PATH` and restart the client. With `notes` present and output paths fresh, make these calls.

| Call | Arguments |
| --- | --- |
| `copywiz_copy` | `{"source":"notes","destination":"notes-copy","verify":true}` |
| `zipwiz_create` | `{"archive":"notes.zip","inputs":["notes-copy"]}` |
| `zipwiz_test` | `{"archive":"notes.zip"}` |
| `zipwiz_extract` | `{"archive":"notes.zip","destination":"restored"}` |

Use an existing parent directory for new destinations. Copy and archive creation destinations must stay outside the source tree.

## Reference {#reference}

| Released read-only tool | Main arguments |
| --- | --- |
| `wiz_status` | Empty object. |
| `spacewiz_scan` | Optional `path` and `threads`. |
| `searchwiz_search` | `query`, optional `path` and `limit`. |
| `zipwiz_list` / `zipwiz_test` | `archive`. |

Tool paths must be relative to your configured workspace. McpWiz validates path components and rejects unsafe filesystem entries. Search builds a temporary index for the requested subfolder. Archive calls use supported built-in unencrypted formats. [Full tool reference](https://github.com/BatchRouter/McpWiz/blob/main/docs/tools.md) · [Path model and operation bounds](https://github.com/BatchRouter/McpWiz/blob/main/docs/design.md)

## MCP development tools {#mcp}

These additional read-only calls require a development build of McpWiz. Native tools appear when a compatible backend is configured. `benchwiz_read_report` reads a file directly. Launch with the same `mcpwiz --root PATH` interface and consult `mcpwiz --help` for local overrides such as `--grepwiz`, `--hashwiz` or `--watchwiz`.

| Tool | Example arguments |
| --- | --- |
| [`searchwiz_search` with kind](../searchwiz/#mcp) | `{"query":"notes","kind":"folder","limit":5}` |
| [`grepwiz_search`](../grepwiz/#mcp) | `{"pattern":"TODO","path":"src","literal":true,"limit":20}` |
| [`hashwiz_hash`](../hashwiz/#mcp) | `{"paths":["notes/meeting-notes.txt"],"algorithm":"sha256"}` |
| [`watchwiz_watch`](../watchwiz/#mcp) | `{"path":"notes","duration_ms":1000,"limit":10}` |
| [`benchwiz_read_report`](../benchwiz/#mcp) | `{"path":"benchmark.json"}` |
| [`copywiz_sync_preview`](../copywiz/#mcp) | `{"source":"notes","destination":"notes-copy","verify":true}` |

The `kind` filter needs a SearchWiz backend with `--kind` support. A backend without that option still handles queries that omit `kind`. Returned folder matches use `"kind":"directory"`.

Grep and watch output are bounded by the tool arguments and server policy. Watch covers one directory and its direct children. Sync preview requires separate existing directories and a CopyWiz backend that supports dry-run sync.

## Troubleshooting {#troubleshooting}

- **A tool fails with backend unavailable.** Run `wiz_status`. Install the matching CLI and ensure it is available on an absolute PATH or configure an absolute executable override. Restart your MCP client.
- **The server fails to start.** Run `mcpwiz --version` using the same executable path. Check that `--root` names an existing directory and that the client launches the server over stdio.
- **A tool rejects an input path.** Supply a path relative to the configured workspace. Write tools require fresh destinations and explicit `--allow-write`.
