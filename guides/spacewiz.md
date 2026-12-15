## Install {#install}

{{online-installer}}

**Windows x64.** Run Setup for the app, Start menu shortcut and terminal scanner on your user PATH. The portable ZIP runs from its extracted folder.

**macOS.** Open the DMG for your processor and drag SpaceWiz into Applications. For the desktop app and terminal links together, download and verify the [shell installer](https://github.com/BatchRouter/SpaceWiz/releases/download/v0.6.4/install.sh), then run `sh ./install.sh --version v0.6.4`.

**Linux x64.** Use `sudo apt install ./spacewiz-linux-x64.deb` on Debian or Ubuntu or `sudo dnf install ./spacewiz-linux-x64.rpm` on Fedora. The portable archive includes the desktop executable and scanner. The published Linux archive uses Ubuntu 24.04 as its build baseline.

{{packages}}

## Quick start {#quick-start}

Open **SpaceWiz**, then choose a drive card or **New scan** and pick a folder. Click the largest tile in **Map** to open that folder. Switch to **List** for entries that take up little or no visible space, including empty files and skipped links. **Find** searches the scan and **Filter this folder** narrows the current folder.

Scan a home folder from a new terminal. The scanner emits a line-based summary including apparent bytes, counts and scan errors.

```powershell
swz $env:USERPROFILE
```

```sh
swz "$HOME"
```

## Recipes {#recipes}

### Review space before cleaning {#review-caches}

Open **Cleaner**, preview the recognized cache and temporary-file groups, and select what to clear. Review the paths and byte counts first. Browser profiles appear separately, and shader or download caches can be rebuilt by their applications. You can also [find byte-identical duplicates with HashWiz](../hashwiz/#duplicate-files) and review any matches before taking action. Use **Installed apps** to compare known sizes and review how the OS would uninstall each app. [Cache locations and app removal details](https://github.com/BatchRouter/SpaceWiz#features)

### Find a setting {#settings-search}

Open **Settings** or press Ctrl+, (Cmd+, on macOS). Press Ctrl+F (Cmd+F on macOS) to search settings. Try `resume` for startup behavior, `network` for saved locations, or `theme` for **Appearance → Shared palette**. A palette change applies to compatible Wiz apps. Select **Use app colors** to restore each app’s default. In Explorer, Ctrl+F still filters the current folder.

### Scan mounted folders {#scan-network}

On Windows, enter a UNC location such as `\\NAS\Media`. On macOS or Linux, mount the share through your operating system and choose its mount directory. The scanner normally skips nested filesystem boundaries in summary mode. Include them explicitly only when you want those files in the result.

```sh
swz --cross-filesystems /mnt
```

### Explore from a terminal · development {#terminal-modes}

Build the updated local scanner with `cargo build --locked --release --no-default-features --bin swz`. These options require the development scanner beyond the released version. Use the resulting `target/release/swz` executable, or `target\release\swz.exe` on Windows.

```sh
swz -sh ./Downloads
swz -h --max-depth=1 ./Downloads
swz --json --max-depth=1 -- ./Downloads
swz --tui ./Downloads
```

Usage modes measure allocated storage by default. Add `--apparent-size` for logical file lengths, `--one-file-system` to stop at mount boundaries, or `--exclude='*.tmp'` to skip matching paths. JSON gives `size_kind`, `entries`, `errors` and `error_count`. In the interactive terminal browser, navigate with arrows, Enter and Backspace. Use `s` to sort, `/` to filter, `?` for help and `q` to exit.

## Reference {#reference}

- **Desktop shortcuts.** Ctrl+O / Cmd+O opens a location, Ctrl+K / Cmd+K finds across the scan, Ctrl+F / Cmd+F focuses the folder filter, and F5 rescans the starting location.
- **Scanner.** `spacewiz-scan` and `swz` run the same scanner. The released summary accepts `--threads N` and `--cross-filesystems`. The development scanner retains the existing plain single-path summary.
- [Official SpaceWiz website and disk-map demo](https://batchrouter.github.io/SpaceWiz/#demo)
- [Scanner, cache sources and supported uninstall routes](https://github.com/BatchRouter/SpaceWiz/tree/main/docs)

## MCP {#mcp}

Install the SpaceWiz scanner alongside [McpWiz](../mcpwiz/#quick-start). In your client call `spacewiz_scan` with `{"path":"Downloads"}`, using a path relative to the configured workspace. Check the returned `complete` flag and diagnostics before using totals.

## Troubleshooting {#troubleshooting}

- **Scan totals differ from the filesystem's Used figure.** The desktop map uses logical file lengths. Sparse files, compression, filesystem metadata, mount boundaries and permissions affect the comparison.
- **A folder or share did not open.** Check that the OS can open it with your account, then rescan. Look for errors and skipped boundaries in the scan report.
- **Linux picker or desktop launch fails.** Enter the path in **New scan** if the picker is unavailable. Consult the release prerequisites for the X11/OpenGL backend and your distribution.
