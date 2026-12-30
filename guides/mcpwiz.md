## Install {#install}

{{online-installer}}

Install McpWiz and the command-line tools for the jobs you want the agent to do. Use the [StoreWiz terminal picker](../storewiz/#terminal-picker) to review a selection or choose the matching downloads on this page. Verify the installed version with `mwz --version`.

**Windows.** Run Setup. It adds McpWiz to the Start menu and puts `mwz` on your PATH. You can also verify and extract the ZIP, then use the absolute path to `mwz.exe` in your MCP client. For a previous installation, the [archived StartWiz portable folder](../startwiz/#windows-portable) is another place to find it.

**macOS 11+ and Linux.** The PKG, DEB and RPM put `mwz` on your PATH. To install only the commands for your account, verify [install.sh](https://github.com/BatchRouter/McpWiz/releases/download/v0.5.3/install.sh) against the release manifest. Run `sh ./install.sh v0.5.3` and ensure `${XDG_BIN_HOME:-$HOME/.local/bin}` is on PATH. The Linux releases require glibc 2.35 or later.

For Claude Desktop, double-click the MCP Bundle from the release and choose the workspace folder.

{{packages}}

[Windows installer script](https://github.com/BatchRouter/McpWiz/releases/download/v0.5.3/install.ps1)

## Quick start {#quick-start}

With Codex CLI, register McpWiz in an existing folder you want an agent to use. The default connection enables read-only workspace tasks. It can read the help for the Wiz project catalog even before any other Wiz tools are installed.

```sh
mkdir -p "$HOME/mcpwiz-demo/notes"
printf '%s\n' 'Review project scope' > "$HOME/mcpwiz-demo/notes/meeting-notes.txt"
codex mcp add mcpwiz -- "$(command -v mwz)" --root "$HOME/mcpwiz-demo"
codex mcp list
```

Install [SearchWiz](../searchwiz/#install) to try the same workspace with filename search. In a new client session, ask “Find filenames containing meeting-notes.” A `searchwiz_search` call reports `notes/meeting-notes.txt` as a relative path. [Client setup and manual configuration](https://github.com/BatchRouter/McpWiz/blob/main/docs/clients.md)

### Use the Windows executable and explicit backend paths {#backend-paths}

Use an absolute executable path when the client cannot find an app on PATH. Each product has a separate option, such as `--searchwiz`, `--grepwiz` or `--startwiz`. Pick the corresponding CLI executable. A file manager or search window is a separate executable from its CLI.

Extract the verified ZIP for your Windows processor to a folder you can keep. This example uses a folder under your account. Set `$server` to the absolute path of the extracted executable. Open a new client session after changing the command.

```powershell
$demo = Join-Path $env:USERPROFILE 'mcpwiz-demo'
$notes = New-Item -ItemType Directory -Force (Join-Path $demo 'notes')
Set-Content -Path (Join-Path $notes.FullName 'meeting-notes.txt') -Value 'Review project scope'
$server = "$env:LOCALAPPDATA\Programs\McpWiz\v0.5.3\mwz.exe"
$search = (Get-Command srw.exe -ErrorAction Stop).Source
codex mcp add mcpwiz -- $server --root $demo --searchwiz $search
codex mcp list
```

If SearchWiz used a portable download, replace the `Get-Command` line with the full path to its extracted CLI.

## Recipes {#recipes}

### Prepare a client connection {#desktop}

Open `mwz desktop` on a graphical system. In **Setup**, choose an existing workspace folder or start with `mwz desktop --root PATH`. Generate Codex TOML or Claude Desktop JSON and copy the configuration into your client. **Backends** shows the paths McpWiz can resolve and links to installation guides, and **Guides** lists all 20 Wiz projects. Leave the separate write, approved HTTP and Windows desktop options off for a read-only workspace connection. Start a fresh client session and call `wiz_status` before using a backend.

A client starts the stdio process with `mwz --root PATH`, or `mcpwiz --root PATH` for an existing configuration. Use the executable and its arguments as separate values. McpWiz prefers short commands such as `gwz` and `awz` over the matching long name in the same PATH directory. An explicit backend path takes precedence. Keep `desktop` out of the server arguments. For multiple roots, register a separate connection for each workspace you need.

A minimal configuration for clients that accept an `mcpServers` object looks like this. Replace both paths with absolute paths appropriate to your system.

```json
{
  "mcpServers": {
    "mcpwiz": {
      "command": "/home/alex/.local/bin/mwz",
      "args": ["--root", "/home/alex/mcpwiz-demo"]
    }
  }
}
```

### Check what the client can use {#backend-status}

Call `wiz_status` with `{}` to inspect the suite and available backends. Call `wiz_guide` with `{"project":"FileWiz"}` for install links and help with that product. Documentation and browser resources are listed alongside executable tools.

Use the archived [StartWiz picker](../startwiz/#dry-run) with `startwiz_plan` and `{"tools":["CopyWiz","ZipWiz"]}` to review an install plan. The call previews the archived catalog without installing anything. For current versions, browse the [StartWiz web directory](https://batchrouter.github.io/StartWiz/#downloads) or run `storewiz --terminal` to [review a selection in StoreWiz](../storewiz/#terminal-picker). Only the separate legacy picker works with `startwiz_plan`.

### Inspect a workspace with read-only tools {#read-only}

| Job | Tool call | Example arguments |
| --- | --- | --- |
| Find text | `grepwiz_search` | `{"pattern":"TODO","path":"src"}` |
| Verify a file digest | `hashwiz_hash` | `{"paths":["notes/meeting-notes.txt"],"algorithm":"sha256"}` |
| Observe file changes briefly | `watchwiz_watch` | `{"path":"notes","timeout_ms":200}` |
| Read a benchmark report | `benchwiz_read_report` | `{"path":"benchmark.json"}` |
| View ZIP member names | `zipwiz_list` | `{"archive":"notes.zip"}` |
| List scan totals | `spacewiz_scan` | `{"path":"notes"}` |

### Copy and archive a workspace folder {#workspace-copy-archive}

To allow workspace writes, register with `--allow-write` and restart the client. With `notes` present and output paths fresh, make these calls.

| Call | Arguments |
| --- | --- |
| `copywiz_copy` | `{"source":"notes","destination":"notes-copy","verify":true}` |
| `zipwiz_create` | `{"archive":"notes.zip","inputs":["notes-copy"]}` |
| `zipwiz_test` | `{"archive":"notes.zip"}` |
| `zipwiz_extract` | `{"archive":"notes.zip","destination":"restored"}` |

Use an existing parent directory for new destinations. Copy and archive creation destinations must stay outside the source tree. With `--allow-write`, `benchwiz_io` can also measure temporary-file I/O in the workspace. Try `{"size_mib":1,"repeat":1,"warmup":0}`.

Use `copywiz_sync_preview` to compare existing directories without writing. Try `{"source":"notes","destination":"notes-copy","verify":true}`. McpWiz verifies equal-size files within a bounded byte budget and reports that it would update a file when it cannot establish equality. With `verify:false`, existing files are marked for update without comparing contents.

### Allow a specific HTTP GET {#api-get}

To use `apiwiz_get`, add `--api-url` followed by the exact complete URL you trust to the server command. Repeat the flag for each URL. An example is `--api-url http://127.0.0.1:8000/status.json` for the [local ApiWiz example](../apiwiz/#quick-start). Then call `apiwiz_get` with `{"url":"http://127.0.0.1:8000/status.json"}`. Use URLs without credentials or secrets. Redirects are disabled.

### Open a Windows preview window {#windows-desktop}

Add `--allow-desktop` on Windows and configure the corresponding executable paths when necessary. Use `filewiz_open` with `{"path":"notes"}`, `keywiz_open` with `{}`, or `shellwiz_preview` with `{}`. These open ordinary windows for you to use. McpWiz validates the initial FileWiz folder; your interaction with desktop apps is outside the server’s workspace controls.

## Reference {#reference}

Tool paths are relative to the configured workspace. McpWiz checks path components before passing them to local tools. Search builds a temporary index for the requested subfolder. Archive calls use supported built-in unencrypted formats. McpWiz offers defined tool calls; it does not run arbitrary terminal commands.

Use `"kind":"file"` or `"kind":"folder"` with `searchwiz_search` to filter results. A true `candidate_limit_reached` means more matches may exist beyond the candidates checked by McpWiz. Use `max_events` to cap the result of `watchwiz_watch`.

[Full tool reference](https://github.com/BatchRouter/McpWiz/blob/main/docs/tools.md) · [Path model and operation bounds](https://github.com/BatchRouter/McpWiz/blob/main/docs/design.md)

## Backend coverage {#mcp}

| Product | What McpWiz does |
| --- | --- |
| SpaceWiz and SearchWiz | Scan disk usage and find files by name. |
| CopyWiz and ZipWiz | Inspect and test archives. With workspace writes enabled, copy, create and extract to new paths. |
| GrepWiz, HashWiz and WatchWiz | Find matching text, calculate file hashes and observe bounded file events. |
| DiskWiz | Plan a hypothetical GPT image with `diskwiz_plan` using `image_size_bytes` and `operations`. Physical drives remain untouched. |
| BenchWiz | Run a bounded temporary-file I/O measurement with writes enabled. |
| ApiWiz | Send an opt-in GET to an exact allowed URL. |
| StartWiz | Show a dry-run plan using the archived standalone picker. |
| ShellWiz, FileWiz and KeyWiz | Open a Windows preview window when opted in. |
| CoreWiz, DesignWiz, DocWiz and McpWiz | Find project information and documented next steps. |

## Troubleshooting {#troubleshooting}

- **Unreleased 0.5.4** · **A report or backend returns invalid JSON.** Check the line and column in the error. McpWiz omits rejected field values from the error it sends to the client. Correct the data at the indicated position and retry.

- **A backend is unavailable.** Run `wiz_status`. Install the command-line backend and ensure it is available on the client’s PATH, or [pass an absolute path](#backend-paths). Restart your MCP client.
- **The server fails to start.** Run `mwz --version` using the same executable path. Check that `--root` names an existing directory and that the client launches the server over stdio.
- **A tool rejects an input path.** Supply a path relative to the configured workspace. Write tools require fresh destinations and explicit `--allow-write`.
- **A desktop or network tool is missing.** The server must explicitly opt in to Windows preview windows or approved URLs. Use `wiz_status` for available options.
