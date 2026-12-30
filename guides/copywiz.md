## Install {#install}

{{online-installer}}

**Windows.** Run the Setup EXE for a per-user install, or use the ZIP and run `.\cwz.exe --help` from the extracted directory. Open a fresh PowerShell window after Setup updates PATH.

**macOS 11+.** Open the Universal DMG and run the enclosed package, or install the PKG directly. The package installs in `/usr/local` and can request administrator authorization.

**Linux.** Use `sudo apt install ./copywiz-linux-x64.deb` or `sudo dnf install ./copywiz-linux-x64.rpm`. On ARM64 use the package with `arm64` in its name.

{{packages}}

### Other packages and installers {#other-packages}

[Apple silicon DMG](https://github.com/BatchRouter/CopyWiz/releases/download/v0.5.9/copywiz-macos-apple-silicon.dmg) · [Apple silicon PKG](https://github.com/BatchRouter/CopyWiz/releases/download/v0.5.9/copywiz-macos-apple-silicon.pkg) · [Intel DMG](https://github.com/BatchRouter/CopyWiz/releases/download/v0.5.9/copywiz-macos-intel.dmg) · [Intel PKG](https://github.com/BatchRouter/CopyWiz/releases/download/v0.5.9/copywiz-macos-intel.pkg) · [Universal archive](https://github.com/BatchRouter/CopyWiz/releases/download/v0.5.9/copywiz-macos-universal.tar.gz) · [Windows script](https://github.com/BatchRouter/CopyWiz/releases/download/v0.5.9/install.ps1) · [macOS and Linux script](https://github.com/BatchRouter/CopyWiz/releases/download/v0.5.9/install.sh)

## Quick start {#quick-start}

In the directory containing an existing `Photos` folder, choose a fresh destination. The source folder contents go directly into the destination. The final report counts verified files and mismatches.

```sh
cwz copy --verify ./Photos ./Photos-verified
```

PowerShell accepts the same relative paths. The executable names `cwz` and `copywiz` are equivalent.

## Recipes {#recipes}

### Copy a folder in the desktop app {#desktop}

Run `cwz desktop` or open **CopyWiz** from your application menu where installed. Add the source file or folder, then choose an existing destination folder. Give the copy a new name if the default would collide, and keep the target outside the source tree. Enable BLAKE3 verification in the copy options, review both paths, then choose **Copy**.

The desktop stages the copy next to the destination and checks again for a name collision before finalizing it. An interrupted or cancelled job discards its staging output after ongoing operations finish. Read the report for the verified count, skipped metadata and errors. The terminal `cwz copy --verify` command remains available for automated jobs.

### Verify a disposable transfer {#sample-copy}

In an empty working directory, create a source and copy it to a new sibling path. This PowerShell fixture uses text files, but content verification also applies to ordinary photos, archives and binaries.

```powershell
New-Item -ItemType Directory Photos
Set-Content -Encoding ascii ./Photos/one.txt 'first file'
Set-Content -Encoding ascii ./Photos/two.txt 'second file'
cwz copy --verify ./Photos ./Photos-verified
```

On macOS or Linux, use `mkdir Photos` and `printf '%s\n' 'first file' > Photos/one.txt` and repeat for `two.txt`. For either shell, confirm that both files passed verification and that the destination contains `one.txt` and `two.txt` directly. Choose a fresh destination before repeating the example.

### Check the storage and keep a report {#copy-report}

```sh
cwz media ./Photos
cwz copy --verify --json ./Photos ./Photos-report > copy-report.json
```

`media` reports best-effort storage detection. CopyWiz chooses an available copy path based on the source, destination and options. Content verification compares regular-file BLAKE3 hashes. Keep the report to inspect errors and metadata notices. To recheck the files later, [save a HashWiz checksum manifest](../hashwiz/#backup-manifest) while the tree is stable.

### Preview an additive sync through McpWiz {#sync-preview}

[Connect McpWiz](../mcpwiz/#quick-start) to a scratch workspace with `Photos` and `Photos-verified` already present. Call `copywiz_sync_preview` with `{"source":"Photos","destination":"Photos-verified","verify":true}`. Review additions and updates before starting a transfer. Files that only exist at the destination are kept. The preview operates within the workspace and writes no files.

## Reference {#reference}

| Command | What it does |
| --- | --- |
| `cwz copy SRC DST` | Copy a file or directory. Use `--verify` for content verification or `--json` for a machine-readable summary. |
| `cwz media PATH` | Show best-effort storage characteristics. |
| `cwz desktop` | Open the desktop copy workflow. |
| `cwz --help` | Show the CLI options, including `--threads N`, `--no-clone`, `--no-times` and `--retries N`. |

Copies preserve supported timestamps and permissions. Review the report for differences involving owners, Windows ACLs, hard links and extended attributes. [Metadata support and Rust/C integration](https://github.com/BatchRouter/CopyWiz#features) · [Benchmarks and reproducible workloads](https://batchrouter.github.io/CopyWiz/research.html)

## MCP {#mcp}

With [McpWiz](../mcpwiz/#quick-start) started using `--allow-write`, call `copywiz_copy` with `{"source":"Photos","destination":"Photos-verified","verify":true}`. Use a new destination outside the source tree with an existing parent. For two existing directories, McpWiz also offers a read-only `copywiz_sync_preview`. The server compares the trees and reports planned additions and updates. It keeps entries that exist only in the destination.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.5.10** · **Sync reports conflicting names.** Run `cwz sync --dry-run SRC DST` against the existing destination. Rename the conflicting source entry and preview again before copying.

- **Verification reports a mismatch.** Review the error path, check for a changing source or storage errors, then retry with a stable source and fresh target.
- **Metadata differs.** Check the target filesystem's capabilities. The report can contain metadata notices even when the file bytes verify.
- **An operand starts with a dash.** Use an explicit relative path such as `./-source.txt` so the leading dash is part of the filename.
