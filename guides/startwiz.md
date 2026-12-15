## Install {#install}

Open the [StartWiz installer catalog](https://batchrouter.github.io/StartWiz/) on Windows, macOS or Linux. Its browser interface identifies the available packages and shows the release tag for each tool.

To run the portal offline, download the [v0.1.2 site archive](https://github.com/BatchRouter/StartWiz/releases/download/v0.1.2/startwiz-v0.1.2.tar.gz) and its [SHA-256 manifest](https://github.com/BatchRouter/StartWiz/releases/download/v0.1.2/SHA256SUMS). Compare the output for your platform with the manifest, then extract the archive and open its `index.html`.

```powershell
Get-FileHash -Algorithm SHA256 .\startwiz-v0.1.2.tar.gz
```

```sh
# macOS
shasum -a 256 ./startwiz-v0.1.2.tar.gz
# Linux
sha256sum ./startwiz-v0.1.2.tar.gz
```

## Quick start {#quick-start}

Choose your operating system and a product. Check the processor label against **Settings → System → About** on Windows, **About This Mac** on macOS, or `uname -m` on Linux. Download the installer or portable package and its release checksum manifest. Verify the file before running the installer or opening the extracted binary.

## Recipes {#recipes}

### Install a Windows tool with Scoop {#scoop}

In PowerShell with Scoop already available, install CopyWiz from the published catalog manifest.

<div data-install-command data-wiz-product="copywiz" data-wiz-os="windows" data-wiz-method="scoop">

```powershell
scoop install https://raw.githubusercontent.com/BatchRouter/StartWiz/main/bucket/copywiz.json
cwz --help
```

</div>

### Verify an app download with SHA-256 {#verify-app}

These examples use pinned SearchWiz filenames. Compare the output for your OS with the [SearchWiz v0.4.2 manifest](https://github.com/BatchRouter/SearchWiz/releases/download/v0.4.2/SHA256SUMS). On Windows, use `Get-FileHash -Algorithm SHA256 .\searchwiz-windows-x64-setup.exe`.

```sh
# Apple Silicon Mac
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
