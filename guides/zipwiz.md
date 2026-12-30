## Install {#install}

{{online-installer}}

**Windows.** Run Setup for the desktop app, Explorer actions and `zwz` on PATH, or extract the CLI ZIP and run `.\zwz.exe --version` from it.

**macOS 12+.** Open the DMG and drag ZipWiz into Applications, or run the PKG to install for everyone on the Mac and use `zwz` in new terminals. The bundled CLI is at `/Applications/ZipWiz.app/Contents/MacOS/zwz`. The CLI archive can also be extracted into a directory on PATH.

**Linux.** Use `sudo apt install ./zipwiz-linux-x64.deb` or `sudo dnf install ./zipwiz-linux-x64.rpm`, substituting the ARM64 filename as needed. The standalone CLI archives contain `zwz` and the notices.

On macOS and Linux, the verified [user installer](https://github.com/BatchRouter/ZipWiz/releases/download/v0.3.15/install.sh) supports `sh ./install.sh --version v0.3.15` or `sh ./install.sh --cli --version v0.3.15`. See the [complete platform requirements](https://github.com/BatchRouter/ZipWiz/blob/main/docs/install.md).

{{packages}}

[Windows install script](https://github.com/BatchRouter/ZipWiz/releases/download/v0.3.15/install.ps1) · [Apple silicon DMG](https://github.com/BatchRouter/ZipWiz/releases/download/v0.3.15/zipwiz-macos-apple-silicon.dmg) · [Intel DMG](https://github.com/BatchRouter/ZipWiz/releases/download/v0.3.15/zipwiz-macos-intel.dmg)

## Quick start {#quick-start}

Run from the parent of an existing `Reports` directory. Keep `reports.zwz` and `restored` as new paths for the example.

```sh
zwz create reports.zwz Reports --preset standard
zwz list reports.zwz
zwz test reports.zwz
zwz extract reports.zwz restored
```

In the desktop app, open an archive to browse its contents or choose **Compress** for a new one. The installed File Manager actions depend on your platform and package.

## Recipes {#recipes}

### Create and restore a shareable ZIP {#shareable-zip}

In an empty working directory, make `Reports/2025` and put one file named `invoice.txt` inside it. In PowerShell, use `New-Item -ItemType Directory -Force ./Reports/2025` and `Set-Content -Encoding ascii ./Reports/2025/invoice.txt 'example invoice'`. In a POSIX shell, use `mkdir -p Reports/2025` and `printf '%s\n' 'example invoice' > Reports/2025/invoice.txt`.

```sh
zwz create reports.zip Reports --format zip --preset standard
zwz test reports.zip
zwz find reports.zip invoice
zwz extract reports.zip restored --member Reports/2025/invoice.txt
```

The final command restores just that member, with its stored path, under `restored`. Use the `.zwz` archive in the quick start for ZipWiz's native format and `.zip` when another extractor needs to open the result.

### Encrypt a native archive interactively {#password-protection}

With the same sample folder, write `zwz create private.zwz Reports --password`, then check it with `zwz test private.zwz --password`. Each command prompts for hidden input. Supply the password when restoring files later. Use `zwz formats` to check encryption support for other formats.

### Find a setting {#settings-search}

Open **Settings** or press Ctrl+, (Cmd+, on macOS). Press Ctrl+F (Cmd+F on macOS) and search for `palette` or `file types`. **Appearance** explains the shared colors that ZipWiz follows while running. Use **File associations → Set as default** to choose ZipWiz for supported archives where your OS allows it.

### Extract a single member or folder {#extract-members}

Try [restoring one file from a sample archive](https://batchrouter.github.io/ZipWiz/restore-one-file/). Download `Workshop-demo.zwz` and extract just `Plan.txt` in the desktop app or terminal.

Get the target path with `zwz list`. Member names use forward slashes even on Windows, and selecting a folder includes its descendants.

```sh
zwz find reports.zwz invoice
zwz extract reports.zwz restored-2025 --member Reports/2025
```

### Check format capabilities {#format-capabilities}

```sh
zwz formats --json
zwz list reports.zwz --json
zwz estimate Reports --preset maximum --json
```

`formats` shows what this installation can read or write. Full packages include a backend for extra formats. A standalone CLI package can use a compatible `7z` or `7zz`. Writing RAR requires separate RAR tooling.

### Split a large archive {#split-recovery}

```sh
zwz split reports.zwz reports.parts.json --part-size 64MiB --parity
zwz join reports.parts.json rejoined.zwz
zwz test rejoined.zwz
```

Keep the manifest and associated parts together. Parity recovers one missing or damaged part per group of eight. [Recovery and volumes](https://github.com/BatchRouter/ZipWiz/blob/main/docs/recovery.md)

## Reference {#reference}

- `zwz COMMAND --help` lists options. `create` accepts `--preset quick|standard|maximum` and `--format`. `list`, `find` and `extract` accept repeatable `--member`.
- `--password` prompts for hidden input. For automation, `--password-stdin` reads one UTF-8 line from a secret manager.
- With `--json`, supported commands emit a single JSON value on stdout. Exit codes are 0 for success, 1 for operation errors and 2 for invalid syntax.
- [CLI reference](https://github.com/BatchRouter/ZipWiz/blob/main/docs/cli.md) · [Formats](https://github.com/BatchRouter/ZipWiz/blob/main/docs/formats.md) · [Desktop](https://github.com/BatchRouter/ZipWiz/blob/main/docs/desktop.md) · [Compression research](https://batchrouter.github.io/ZipWiz/research/)

## MCP {#mcp}

Configure [McpWiz](../mcpwiz/#quick-start) with `zwz` installed. Use `zipwiz_list` or `zipwiz_test` with `{"archive":"reports.zwz"}`. With `--allow-write`, `zipwiz_create` and `zipwiz_extract` can write new paths. MCP supports built-in unencrypted formats.

## Troubleshooting {#troubleshooting}

- **Extraction blocks an overwrite.** Pick an empty output directory or choose a more specific member. Extraction checks conflicts with files already in the destination.
- **Format unavailable.** Compare `zwz formats` with the format guide. A standalone CLI can have fewer available formats than a full package.
- **A volume is missing.** Check the manifest, available parts and parity limits. Run `zwz test` on the reconstructed archive before reusing it.
