## Install {#install}

[Get the latest StartWiz release](https://github.com/BatchRouter/StartWiz/releases/latest). The offline examples in this guide use v0.2.22. Always use the checksums from the release you download.

{{online-installer}}

To use the terminal picker, run the StartWiz launcher in an interactive terminal. It downloads the temporary picker, verifies its SHA-256, then removes it when you exit. You choose which tools the picker installs.

**Windows PowerShell**

```powershell
irm https://batchrouter.github.io/StartWiz/install.ps1 | iex
```

**Linux and macOS**

```sh
curl -fsSL https://batchrouter.github.io/StartWiz/install.sh | sh
```

Use the arrow keys to move and **Space** to select tools. Press **Enter** to review and **Y** to install. **Esc** returns from review or exits the picker. **Ctrl+C** cancels from either view. The picker shows compatible builds for your system and labels previews.

The picker offers 17 stable apps on Windows, Linux and macOS for both x64 and ARM64. On Windows 11, FileWiz and KeyWiz previews support both processors and ShellWiz supports x64. On Linux x64, the picker can install FileWiz and KeyWiz for your account. Follow the [Linux desktop instructions](../shellwiz/#install) to set up ShellWiz separately.

For a standalone Linux picker, download the [x64 AppImage](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-linux-x64.AppImage) or [ARM64 AppImage](https://github.com/BatchRouter/StartWiz/releases/download/v0.2.22/startwiz-linux-arm64.AppImage). Check the file against the release manifest, make it executable and open it to select apps.

[Read the PowerShell launcher](https://batchrouter.github.io/StartWiz/install.ps1) · [Read the shell launcher](https://batchrouter.github.io/StartWiz/install.sh) · [Browse individual downloads](https://batchrouter.github.io/StartWiz/#downloads)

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

## Quick start {#quick-start}

Try selecting CopyWiz and ZipWiz in the picker. Check both versions and actions in the review screen before confirming. Open a new terminal and run `cwz --version` and `zwz --version` after the installers finish. If a standalone installer prints a binary folder outside PATH, run the command from that folder.

If you prefer individual downloads, choose your operating system in the [web catalog](https://batchrouter.github.io/StartWiz/#downloads). Check the processor label against **Settings → System → About** on Windows, **About This Mac** on macOS, or `uname -m` on Linux. Verify the package against the checksum manifest before opening it.

## Recipes {#recipes}

### Choose StartWiz setup or an offline download {#ewz-packages}

**StartWiz-Setup.ewz** opens a picker. The 0.2.22 release needs an internet connection to download and verify each tool after you confirm. Its catalog can include earlier versions.

To prepare an offline installation, download the native archive for the target operating system and CPU from the tool's guide. Verify it against the matching release checksum before transferring it. Keep the installation instructions with the archive.

### Set up GrepWiz on Windows with ExeWiz {#ewz-windows}

1. Download the matching Windows launcher kit from the [ExeWiz guide](../exewiz/#install), verify it and extract the ZIP.
2. Download **StartWiz-Setup.ewz** from [Install](#install). Compare its SHA-256 with the StartWiz checksum list.
3. In **ExeWiz.exe**, choose **Open package** and open the setup file. Approve the launch and select **GrepWiz** in the picker.
4. Review the version and confirm the installation. Use the path shown by StartWiz or open a fresh terminal if the package adds itself to PATH. Run `gwz --version` to check the installed version.

### Open a Windows portable app {#windows-portable}

When StartWiz extracts a Windows portable ZIP, it prints the executable path under `%LOCALAPPDATA%\StartWiz\Portable\<Product>\<version>\`. The folder name uses the version printed by the picker. Keep the executable beside its companion files.

For McpWiz, use the printed absolute `mwz.exe` path as the executable in your MCP client. For a backend outside the client’s PATH, pass its absolute path with the matching option, such as `--searchwiz` or `--grepwiz`. [McpWiz client setup and backend paths](../mcpwiz/#backend-paths)

### Review a plan without installing {#dry-run}

Download and verify the [standalone picker](https://github.com/BatchRouter/StartWiz/releases/tag/v0.2.22) for your system. On Linux and macOS, mark it executable with `chmod +x`. With the binary on PATH as `startwiz`, run:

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

These examples use pinned SearchWiz filenames. Compare the output for your OS with the [SearchWiz v0.4.9 manifest](https://github.com/BatchRouter/SearchWiz/releases/download/v0.4.9/SHA256SUMS). On Windows, use `Get-FileHash -Algorithm SHA256 .\searchwiz-windows-x64-setup.exe`.

```sh
# Apple silicon Mac
shasum -a 256 ./searchwiz-macos-apple-silicon.dmg
# Linux x64
sha256sum ./searchwiz-linux-x64.deb
```

## Reference {#reference}

The catalog links to native packages and portable archives by architecture. Windows packages commonly include a Setup EXE and ZIP. macOS packages use DMG, PKG or tar archives. Linux packages use DEB, RPM or portable tar archives where supported. Availability is per product. [Portal](https://batchrouter.github.io/StartWiz/) · [Pinned catalog source](https://github.com/BatchRouter/StartWiz/blob/main/src/products.mjs) · [Checkout and verification](https://github.com/BatchRouter/StartWiz#build-from-source)

## Troubleshooting {#troubleshooting}

- **The catalog shows an older tag.** Its links are pinned to audited releases. Check the product's GitHub Releases page for newer tags and use the checksum manifest from the same tag.
- **There is no installer for your architecture.** Look for a compatible portable package or follow the source build in the product guide.
- **A hash differs.** Download the file and manifest again from the same release. Compare the entry on the exact filename before running the package.
