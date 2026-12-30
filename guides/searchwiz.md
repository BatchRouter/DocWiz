## Install {#install}

{{online-installer}}

**Windows.** Run the Setup EXE for Start menu and PATH integration. Open a new PowerShell window afterward. The portable ZIP can run from its extracted folder.

**macOS 11+.** Open the DMG and drag SearchWiz into Applications, or run the PKG, which also puts the commands on your PATH. The CLI lives in `SearchWiz.app/Contents/MacOS/`. The [shell installer](https://github.com/BatchRouter/SearchWiz/releases/download/v0.4.11/install.sh) also installs the command in `~/.local/bin`. Verify the script against the release manifest, then run `sh ./install.sh --version v0.4.11`.

**Linux.** Use `sudo apt install ./searchwiz-linux-x64.deb` or `sudo dnf install ./searchwiz-linux-x64.rpm`. On ARM64, use the package with `arm64` in its name. The native packages include the GNOME search provider.

{{packages}}

### Other packages and installers {#other-packages}

[Windows script](https://github.com/BatchRouter/SearchWiz/releases/download/v0.4.11/install.ps1) · [Apple silicon DMG](https://github.com/BatchRouter/SearchWiz/releases/download/v0.4.11/searchwiz-macos-apple-silicon.dmg) · [Intel DMG](https://github.com/BatchRouter/SearchWiz/releases/download/v0.4.11/searchwiz-macos-intel.dmg)

## Quick start {#quick-start}

In the desktop app, pick the folders to index, choose **Start indexing**, and type part of a filename or folder name. The desktop and terminal share the same per-user index. The index records names and paths, with [GrepWiz text and regex searches](../grepwiz/#context) available for file contents.

In a terminal, index a source first. `index` sets the saved roots, so pass every folder you want to keep searching.

```powershell
srw index (Join-Path $env:USERPROFILE 'Documents')
srw search "report" --limit 10
srw status
```

```sh
srw index "$HOME/Documents"
srw search "report" --limit 10
srw status
```

## Recipes {#recipes}

### Find a newly saved report from your desktop {#quick-search}

Start with **Search sources** and add the folder where you save reports. Save sources and wait for the results footer to show the indexed location. Create `quarterly-report.txt` in that folder, then search for `quarterly-report`. An active indexer updates the local index as files change. Use **Rebuild index** if you need to refresh all saved sources.

On Windows, press Ctrl+Shift+K to open quick search while SearchWiz runs in the notification area. Type the same text and press Enter on the result. In **Settings → Global shortcut**, change or reset the binding if another app claims it. On Linux, the DEB and RPM packages also register a GNOME search provider.

### Consume the matching paths {#json-results}

```sh
srw --json search "invoice" --limit 25
```

Use JSON for scripts that need to distinguish a filename from output formatting. Quote search text containing spaces. Run `srw roots` to check which folders are represented.

### Move or compact the local index {#index-storage}

From a directory where you want to keep the index, run these commands or select **Settings → Index storage**. Keep the index on a local disk even if a search source is on a share.

```sh
srw storage show
srw storage move ./search-index
srw storage compact
```

`srw storage move --default` returns the index to the default location. Compaction may need temporary free space on the index drive.

### Read a result's kind in JSON {#result-kinds}

Run `srw --json search "report" --limit 25`. Use the kind in each returned record to distinguish files and directories when consuming results in a script. McpWiz's `searchwiz_search` tool can also filter candidates by file or folder.

### Find a setting {#settings-search}

Open **Settings** or press Ctrl+, (Cmd+, on macOS). Press Ctrl+F (Cmd+F on macOS) and search for `folder`, `shortcut` or `palette`. Use **Search sources** to manage indexed folders, **Index storage** to choose where they are stored, or **Appearance → Shared palette** to change colors across compatible Wiz apps. Save source or storage changes in the corresponding section.

### Watch indexing progress {#index-progress}

When the desktop is indexing, check the footer for counts and the location it is scanning. In a separate terminal, use `srw status` to see the state of the saved index. If a location goes offline, check the offline count in the desktop app, reconnect the source and rebuild from the saved roots if needed.

## Reference {#reference}

| Command | What it does |
| --- | --- |
| `srw roots` / `srw roots suggested` | List saved or suggested roots. |
| `srw rebuild` | Refresh the index using saved roots. |
| `srw background` | Update the index as folders change while this command runs. |
| `srw startup status` / `srw startup enable` / `srw startup disable` | Inspect or change the indexer's sign-in startup. |
| `searchwiz-cli` / `srw` | Equivalent commands. The packages keep the old FindWiz aliases `findwiz-cli` and `fwz`. |

[Official site and demo](https://batchrouter.github.io/SearchWiz/#demo) · [Windows quick search](https://github.com/BatchRouter/SearchWiz/blob/main/docs/windows-search.md) · [Performance methodology](https://github.com/BatchRouter/SearchWiz/blob/main/docs/performance.md)

## MCP {#mcp}

Configure [McpWiz](../mcpwiz/#quick-start) with the SearchWiz CLI installed. Call `searchwiz_search` with `{"query":"invoice","path":"Documents","limit":10}`. It builds a temporary index for the requested workspace subtree and returns relative paths.

Add `"kind":"file"` or `"kind":"folder"` to filter the returned candidates. If `candidate_limit_reached` is true, more matches may exist beyond the candidates checked by McpWiz.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.4.12** · **Windows folder exclusions.** The same exclusion applies to drive and network paths in both ordinary and extended Windows formats, including live updates. Refresh the index once to remove entries that matched an exclusion before the update.

- **Results are missing.** Confirm `srw roots` includes the folder, run `srw status` and reconnect any offline drives. Consult the desktop footer for paths skipped during indexing.
- **`srw` cannot be found.** Restart the shell after setup. For an extracted archive, run the CLI directly from the extracted location. A shell install typically links it into `~/.local/bin`.
- **Upgrading from FindWiz.** Quit the legacy desktop and stop old `fwz background` jobs first. SearchWiz reopens legacy settings and custom index locations. Use the same install route to preserve integration. [Upgrade instructions](https://github.com/BatchRouter/SearchWiz#upgrade-from-findwiz)
