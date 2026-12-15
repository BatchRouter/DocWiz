## Install {#install}

{{online-installer}}

**Windows.** Run the Setup EXE for a per-user install, or use the ZIP and run `.\cwz.exe --help` from the extracted directory. Open a fresh PowerShell window after Setup updates PATH.

**macOS 11+.** Open the Universal DMG and run the enclosed package, or install the PKG directly. The package installs in `/usr/local` and can request administrator authorization.

**Linux.** Use `sudo apt install ./copywiz-linux-x64.deb` or `sudo dnf install ./copywiz-linux-x64.rpm`. On ARM64 use the package with `arm64` in its name.

{{packages}}

## Quick start {#quick-start}

In the directory containing an existing `Photos` folder, choose a fresh destination. The source folder contents go directly into the destination. The final report counts verified files and mismatches.

```sh
cwz copy --verify ./Photos ./Photos-verified
```

PowerShell accepts the same relative paths. The executable names `cwz` and `copywiz` are equivalent.

## Recipes {#recipes}

### Check the storage and keep a report {#copy-report}

```sh
cwz media ./Photos
cwz copy --verify --json ./Photos ./Photos-report > copy-report.json
```

`media` reports best-effort storage detection. CopyWiz chooses an available copy path based on the source, destination and options. Content verification compares regular-file BLAKE3 hashes. Keep the report to inspect errors and metadata notices. To recheck the files later, [save a HashWiz checksum manifest](../hashwiz/#backup-manifest) while the tree is stable.

### Preview an additive sync · development {#sync-preview}

The development CLI adds `sync` for directory trees. A dry run calculates the copy plan without modifying either tree. `--verify` compares contents before skipping files and verifies completed writes. Destination-only entries are kept.

```sh
cwz sync --dry-run --verify --json ./Photos ./Photos-verified
cwz sync --verify ./Photos ./Photos-verified
```

By default, sync skips files with the same size and modification time. Check `files_to_copy`, `files_unchanged` and `errors_total` in the dry-run JSON before applying a sync.

## Reference {#reference}

| Command | What it does |
| --- | --- |
| `cwz copy SRC DST` | Copy a file or directory. Use `--verify` for content verification or `--json` for a machine-readable summary. |
| `cwz media PATH` | Show best-effort storage characteristics. |
| `cwz copy --progress SRC DST` | Development. Request progress on standard error. JSON output remains on standard output. |
| `cwz copy --help` | Development. Show help for the copy subcommand. |

Copies preserve supported timestamps and permissions. Review the report for differences involving owners, Windows ACLs, hard links and extended attributes. [Metadata support and Rust/C integration](https://github.com/BatchRouter/CopyWiz#features) · [Benchmarks and reproducible workloads](https://batchrouter.github.io/CopyWiz/research.html)

## MCP {#mcp}

With [McpWiz](../mcpwiz/#quick-start) started using `--allow-write`, call `copywiz_copy` with `{"source":"Photos","destination":"Photos-verified","verify":true}`. Use a new destination outside the source tree with an existing parent. For two existing directories, McpWiz also offers a read-only `copywiz_sync_preview`. The server compares the trees and reports planned additions and updates. It keeps entries that exist only in the destination.

## Troubleshooting {#troubleshooting}

- **Verification reports a mismatch.** Review the error path, check for a changing source or storage errors, then retry with a stable source and fresh target.
- **Metadata differs.** Check the target filesystem's capabilities. The report can contain metadata notices even when the file bytes verify.
- **An operand starts with a dash.** The development parser accepts `cwz copy -- -source.txt -destination.txt`. For older shells or releases, an explicit path like `./-source.txt` avoids interpreting the name as an option.
