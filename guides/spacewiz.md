## Install {#install}

{{online-installer}}

**Windows.** Run Setup for the app, Start menu shortcut and terminal scanner on your user PATH. The portable ZIP runs from its extracted folder.

**macOS.** Open the DMG and drag SpaceWiz into Applications, or run the PKG, which also puts `swz` and `spacewiz-scan` on your PATH. To install for your account only, download and verify the [shell installer](https://github.com/BatchRouter/SpaceWiz/releases/download/v0.7.3/install.sh), then run `sh ./install.sh --version v0.7.3`.

**Linux.** Use `sudo apt install ./spacewiz-linux-x64.deb` on Debian or Ubuntu or `sudo dnf install ./spacewiz-linux-x64.rpm` on Fedora. On ARM64, use the package with `arm64` in its name. The archive includes the desktop executable and scanner. The Linux files need glibc 2.35 or later.

{{packages}}

### Other packages and installers {#other-packages}

[Windows script](https://github.com/BatchRouter/SpaceWiz/releases/download/v0.7.3/install.ps1) · [Apple silicon DMG](https://github.com/BatchRouter/SpaceWiz/releases/download/v0.7.3/spacewiz-macos-apple-silicon.dmg) · [Intel DMG](https://github.com/BatchRouter/SpaceWiz/releases/download/v0.7.3/spacewiz-macos-intel.dmg)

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

### Find which project folder grew {#compare-folders}

Open **New scan** on a project folder that contains `src` and a build-output folder such as `target`. In **Map**, select the larger tile and use **List** to inspect exact sizes and paths. Read error and skip counts before comparing totals. Use F5 to rescan after building or moving files, then use the same starting folder for the comparison.

To focus on the files you can review safely, use **Filter this folder** for a name such as `target`. Use **Find** when you need the full scanned tree. For a terminal record, run `swz ./target` from the project root and save the apparent-byte total along with the date and scan path.

### Review space before cleaning {#review-caches}

Open **Cleaner**, preview the recognized cache and temporary-file groups, and select what to clear. Review the paths and byte counts first. Browser profiles appear separately, and shader or download caches can be rebuilt by their applications. You can also [find byte-identical duplicates with HashWiz](../hashwiz/#duplicate-files) and review any matches before taking action. Use **Installed apps** to compare known sizes and review how the OS would uninstall each app. [Cache locations and app removal details](https://github.com/BatchRouter/SpaceWiz#features)

### Find a setting {#settings-search}

Open **Settings** or press Ctrl+, (Cmd+, on macOS). Press Ctrl+F (Cmd+F on macOS) to search settings. Try `resume` for startup behavior, `network` for saved locations, or `theme` for **Appearance → Shared palette**. A palette change applies to compatible Wiz apps. Select **Use app colors** to restore each app’s default. In Explorer, Ctrl+F still filters the current folder.

### Scan mounted folders {#scan-network}

On Windows, enter a UNC location such as `\\NAS\Media`. On macOS or Linux, mount the share through your operating system and choose its mount directory. The scanner normally skips nested filesystem boundaries in summary mode. Include them explicitly only when you want those files in the result.

```sh
swz --cross-filesystems /mnt
```

### Save a terminal scan report {#terminal-modes}

Scan a folder with a fixed worker count and redirect the summary to a file. Run this from the parent of `Downloads`.

```sh
swz --threads 2 ./Downloads > downloads-scan.txt
```

Record the path and time alongside the summary. Use the same path and mount-boundary setting when comparing reports. For the interactive folder map and local filters, open the desktop app.

## Reference {#reference}

- **Desktop shortcuts.** Ctrl+O / Cmd+O opens a location, Ctrl+K / Cmd+K finds across the scan, Ctrl+F / Cmd+F focuses the folder filter, and F5 rescans the starting location.
- **Scanner.** `spacewiz-scan` and `swz` run the same scanner. The released summary accepts `--threads N` and `--cross-filesystems`.
- [Official SpaceWiz website and disk-map demo](https://batchrouter.github.io/SpaceWiz/#demo)
- [Scanner, cache sources and supported uninstall routes](https://github.com/BatchRouter/SpaceWiz/tree/main/docs)

## MCP {#mcp}

Install the SpaceWiz scanner alongside [McpWiz](../mcpwiz/#quick-start). In your client call `spacewiz_scan` with `{"path":"Downloads"}`, using a path relative to the configured workspace. Check the returned `complete` flag and diagnostics before using totals.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.7.4** · **The watched folder was replaced.** If the system reports missed changes, the live map checks the watch again before refreshing. If the folder is still unavailable, check the path and reopen it.

- **Scan totals differ from the filesystem's Used figure.** The desktop map uses logical file lengths. Sparse files, compression, filesystem metadata, mount boundaries and permissions affect the comparison.
- **A folder or share did not open.** Check that the OS can open it with your account, then rescan. Look for errors and skipped boundaries in the scan report.
- **Linux picker or desktop launch fails.** Enter the path in **New scan** if the picker is unavailable. Consult the release prerequisites for the X11/OpenGL backend and your distribution.
