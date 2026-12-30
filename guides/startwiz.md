## Install {#install}

[Open StartWiz](https://batchrouter.github.io/StartWiz/#downloads) to find direct downloads, portable archives, commands and checksums. The web directory links to the [Wiz report](https://batchrouter.github.io/StartWiz/report/).

{{online-installer}}

### Read the archived catalog offline {#offline-site}

The [v0.2.22 archive](https://github.com/BatchRouter/StartWiz/releases/tag/v0.2.22) includes the old desktop and terminal pickers. Their bundled catalog can offer older versions. Use [StoreWiz](../storewiz/#quick-start) to install and update current tools.

If you maintain the Linux picker, build from the current source branch with its checked-in lockfile. The [desktop lockfile](https://github.com/BatchRouter/StartWiz/blob/main/desktop/Cargo.lock) includes D-Bus fixes that the original download predates.

To run the portal offline, download the [v0.2.22 site archive](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-v0.2.22.tar.gz) and its [SHA-256 manifest](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/SHA256SUMS). Compare the output for your platform with the manifest, then extract the archive and open its `index.html`.

```powershell
Get-FileHash -Algorithm SHA256 .\startwiz-v0.2.22.tar.gz
```

```sh
# macOS
shasum -a 256 ./startwiz-v0.2.22.tar.gz
# Linux
sha256sum ./startwiz-v0.2.22.tar.gz
```

### Archived picker files {#other-packages}

These downloads reproduce the old picker and its bundled versions. For current releases use the web directory or [StoreWiz](../storewiz/#quick-start). Check every file against the v0.2.22 manifest above.

[Windows x64](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-windows-x64.exe) · [Windows ARM64](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-windows-arm64.exe) · [Linux x64 terminal](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-linux-x64) · [Linux ARM64 terminal](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-linux-arm64) · [Linux x64 AppImage](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-linux-x64.AppImage) · [Linux ARM64 AppImage](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-linux-arm64.AppImage) · [Mac on Intel](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-macos-x64) · [Mac on Apple silicon](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-macos-arm64) · [Archived setup](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/StartWiz-Setup.ewz) · [PowerShell script](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/install.ps1) · [Shell script](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/install.sh)

## Quick start {#quick-start}

1. Search for `SearchWiz` under [Downloads](https://batchrouter.github.io/StartWiz/#downloads) or browse the [Files and search section](https://batchrouter.github.io/StartWiz/#find).
2. Select your operating system. Expand **Downloads and checksums** on the product card for direct links. **Download SearchWiz** opens its GitHub release. Check the processor under **Settings → System → About** on Windows, **About This Mac** on macOS, or with `uname -m` on Linux.
3. Choose the correct package. Expand **Other downloads and commands** for additional architectures, package formats and terminal commands.
4. Compare the file with the [SHA-256 manifest](#verify-app) for its release. Follow the platform instructions or open an `.ewz` file with [ExeWiz](../exewiz/#install).

## Recipes {#recipes}

### Choose a file tool {#choose-a-tool}

- If you remember part of a filename, [search the local index with SearchWiz](../searchwiz/#quick-start). If you remember a phrase in the file, [look for matching lines with GrepWiz](../grepwiz/#context).
- If your drive is nearly full, [locate large folders with SpaceWiz](../spacewiz/#quick-start). To compare files with different names, [check for identical contents with HashWiz](../hashwiz/#duplicate-files).
- To move a folder to another drive, [verify the transfer with CopyWiz](../copywiz/#quick-start). To recover just one document from a backup archive, [extract it with ZipWiz](../zipwiz/#extract-members).

### Choose StoreWiz or an offline download {#ewz-packages}

With an internet connection, use [StoreWiz](../storewiz/#quick-start) to install several apps at once. StoreWiz checks each package and displays its progress in the queue.

To prepare an offline installation, download the native archive for the target operating system and CPU from the tool's guide. Verify it against the matching release checksum before transferring it. Keep the installation instructions with the archive.

### Set up GrepWiz on Windows with StoreWiz {#ewz-windows}

1. Download **StoreWiz-Setup.ewz** and its SHA-256 manifest from [Install](#install). Compare the file hash with its entry.
2. Choose **Open package** in [ExeWiz](../exewiz/#install), then open the verified StoreWiz package.
3. In StoreWiz, find **GrepWiz**, check the publisher and version, then choose **Install**. For a standalone terminal command, use the [GrepWiz command installers](../grepwiz/#install).

### Find a Windows app from the archived picker {#windows-portable}

When the archived StartWiz v0.2.22 picker extracts a Windows portable ZIP, it prints the executable path under `%LOCALAPPDATA%\StartWiz\Portable\<Product>\<version>\`. The folder name uses the version printed by the picker. Keep the executable beside its companion files.

For McpWiz, use the printed absolute `mwz.exe` path as the executable in your MCP client. For a backend outside the client’s PATH, pass its absolute path with the matching option, such as `--searchwiz` or `--grepwiz`. [McpWiz client setup and backend paths](../mcpwiz/#backend-paths)

### Review a plan without installing {#dry-run}

To preview the current selection, use [StoreWiz in a terminal](../storewiz/#terminal-picker).

To reproduce a plan with the older catalog, download and verify the [archived standalone picker](https://github.com/BatchRouter/StartWiz/releases/tag/v0.2.22) for your system. On Linux and macOS, mark it executable with `chmod +x`. With the binary on PATH as `startwiz`, run:

```sh
startwiz --list
startwiz --dry-run CopyWiz ZipWiz
```

Use `startwiz --plain` for the numbered interactive menu.

### Install a Windows tool with Scoop {#scoop}

In PowerShell with Scoop already available, install CopyWiz from the published catalog manifest.

<div data-install-command data-wiz-product="copywiz" data-wiz-os="windows" data-wiz-method="scoop">

```powershell
scoop install https://raw.githubusercontent.com/BatchRouter/StartWiz/main/bucket/copywiz.json
cwz --help
```

</div>

### Verify an app download with SHA-256 {#verify-app}

These examples use pinned SearchWiz filenames. Compare the output for your OS with the [SearchWiz v0.4.12 manifest](https://github.com/BatchRouter/SearchWiz/releases/download/v0.4.12/SHA256SUMS). On Windows, use `Get-FileHash -Algorithm SHA256 .\searchwiz-windows-x64-setup.exe`.

```sh
# Apple silicon Mac
shasum -a 256 ./searchwiz-macos-apple-silicon.dmg
# Linux x64
sha256sum ./searchwiz-linux-x64.deb
```

### Follow Wiz releases in an Atom reader {#release-feed}

Near the bottom of [StartWiz](https://batchrouter.github.io/StartWiz/), copy the [Release feed](https://batchrouter.github.io/StartWiz/releases.atom) link address and paste it into your Atom reader. If your reader can discover feeds automatically, paste the StartWiz homepage address instead.

Each entry shows one product’s current verified version, its GitHub publication date and a link to that exact release. StartWiz labels previews and leaves out drafts and older versions. The feed refreshes with the directory’s scheduled updates.

Subscribing does not install or update apps. To get a new version, use [StoreWiz](../storewiz/#quick-start) or [choose a download](#quick-start).

### Compare dev, main and releases {#release-status}

Open the [Wiz report](https://batchrouter.github.io/StartWiz/report/). Check its snapshot time first. Compare the **Main** and **Dev** columns, then check whether the release contains the same files as main. A merge can add a commit and still have identical file contents.

Select [Release differs](https://batchrouter.github.io/StartWiz/report/?view=branches&state=Release+differs) under **Dev vs main**. **Docs/site only** means the complete comparison contains only recognized documentation and static website paths. **Other paths** includes code, scripts, packaging, workflows and unrecognized paths. **Scope unknown** covers missing evidence, older snapshots and comparisons that reach the file limit.

Use **Details** to compare the exact commits. A difference alone cannot tell you whether a new build is needed. The scope filters also work in the offline report and the **Release change scope** column appears in the CSV export.

Choose **Other branches** for open work and unmerged changes. Select **All branches** if you also want merged branches. Save an offline copy of the complete public snapshot, or choose **CSV** to export the matching rows. A scheduled build checks twice an hour. **Refresh** looks for a newer published snapshot.

To try a new mail app, search the web directory for [MailWiz](../mailwiz/#quick-start). Check the developer preview warning. Use the temporary demo to open a local message before connecting an account. The archived StartWiz command still uses the version list that came with it.

## Reference {#reference}

The catalog links to native packages and portable archives by architecture. Windows packages commonly include a Setup EXE and ZIP. macOS packages use DMG, PKG or tar archives. Linux packages use DEB, RPM or portable tar archives where supported. Availability is per product. [Portal](https://batchrouter.github.io/StartWiz/) · [Catalog source](https://github.com/BatchRouter/StartWiz/blob/main/src/products.mjs) · [Checkout and verification](https://github.com/BatchRouter/StartWiz#build-the-website)

## Troubleshooting {#troubleshooting}

- **The catalog shows an older version.** StartWiz checks release files and checksums before publishing newer download links. The offline archive keeps its original catalog. Check the product's GitHub Releases page for newer tags and use the checksum manifest from the same tag.
- **There is no installer for your architecture.** Look for a compatible portable package or follow the source build in the product guide.
- **A hash differs.** Download the file and manifest again from the same release. Compare the entry on the exact filename before running the package.
