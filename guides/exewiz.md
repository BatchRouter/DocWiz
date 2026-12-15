## Install {#install}

ExeWiz 0.5.0 is a **developer preview**. Choose the native launcher kit that matches your operating system and processor. Each kit contains the desktop launcher, the `ewiz` CLI, examples and the offline handbook.

| Platform | Native launcher kit |
| --- | --- |
| Windows x64 | [ExeWiz ZIP](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/ExeWiz-0.5.0-windows-x64.zip) |
| Windows ARM64 | [ExeWiz ZIP](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/ExeWiz-0.5.0-windows-arm64.zip) |
| Linux x64 | [ExeWiz tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/ExeWiz-0.5.0-linux-x64.tar.gz) |
| Linux ARM64 | [ExeWiz tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/ExeWiz-0.5.0-linux-arm64.tar.gz) |
| macOS Intel (x64) | [ExeWiz tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/ExeWiz-0.5.0-macos-x64.tar.gz) |
| macOS Apple silicon (ARM64) | [ExeWiz tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/ExeWiz-0.5.0-macos-arm64.tar.gz) |

Compare the download with the matching filename in [SHA256SUMS](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/SHA256SUMS). Windows and Linux previews are unsigned. macOS previews use ad-hoc signing and lack Apple notarization. Keep your system's security protections enabled. Finder launch and file association verification are pending. See the [macOS test plan](https://github.com/BatchRouter/ExeWiz/blob/main/docs/macos-testing.md).

Use the command for your platform and substitute the filename you downloaded.

**Windows PowerShell**

```powershell
Get-FileHash .\ExeWiz-0.5.0-windows-x64.zip -Algorithm SHA256
```

**Linux**

```sh
sha256sum ./ExeWiz-0.5.0-linux-x64.tar.gz
```

**macOS**

```sh
shasum -a 256 ./ExeWiz-0.5.0-macos-arm64.tar.gz
```

After the hash matches, extract the archive to a new folder. In that folder, open `ExeWiz.exe` on Windows, run `./ExeWiz` in a graphical Linux session, or open `ExeWiz.app` on macOS.

## Quick start {#quick-start}

Select **Open package** and open the kit's `Orbit.ewz` example. Choose **Enable double-click** if you want to open packages with this launcher from your file manager. To install Wiz tools, use the same **Open package** action with a [StartWiz or tool online installer](../startwiz/#install), then review and confirm the selection in StartWiz.

The same online setup file can open StartWiz from any of the six launcher kits. StartWiz installs each tool only where that tool has a compatible build. Check the tool's guide for platform availability.

## Recipes {#recipes}

### Verify and open an offline Wiz app {#offline-app}

Download **GrepWiz.ewz** from the [GrepWiz guide](../grepwiz/#install) and verify its SHA-256 against the StartWiz release manifest. From the extracted ExeWiz kit, run these checks, substituting the actual file path. In PowerShell, use `.\ewiz.exe` in place of `./ewiz`.

```sh
./ewiz inspect GrepWiz.ewz
./ewiz test GrepWiz.ewz
```

Open the file with the ExeWiz desktop launcher, review the package and approve the launch. The package already contains its native payloads. A package for a limited-platform product, such as a Windows preview, still requires a supported platform. A file named **GrepWiz-Setup.ewz** instead opens a StartWiz install review and downloads the selected native release after confirmation.

### Package native builds for supported targets {#platform-specific}

For your own native app, use `ewiz init recipe.json --native` to create a template. Fill in an existing build folder and executable entry for each architecture you support. Remove template rows that you cannot supply. Pack the app with extraction testing, then inspect the resulting archive.

```sh
./ewiz pack recipe.json -o MyApp.ewz --platform-specific --test
./ewiz inspect MyApp.ewz
```

`--platform-specific` in ExeWiz 0.5.0 selects the format that can carry a native subset. A portable recipe uses one portable build. A full multi-platform native recipe can still use all six targets. Choose a new output file outside the source folders and test launch on the systems you advertise.

### Build a portable Lua example {#build-lua}

Open a shell in the extracted kit. On Windows, use `.\ewiz.exe` in place of `./ewiz`.

```sh
./ewiz new Counter --language lua
./ewiz doctor Counter
./ewiz build Counter --universal -o Counter.ewz --test
./ewiz run Counter.ewz
```

Approve your own example to see a count that persists when you reopen the same package. Build and development commands can run project scripts, so use them on projects you trust.

## Reference {#reference}

ExeWiz can open `.ewz` and `.ewiz` files, run portable Lua and WebAssembly commands and package browser games. Native packages assemble existing platform builds, with each build supplying its own supported operating system and CPU architecture.

[Website](https://batchrouter.github.io/ExeWiz/) · [Release notes](https://github.com/BatchRouter/ExeWiz/releases/tag/v0.5.0) · [Offline handbook](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.0/ExeWiz-Manual.html) · [CLI reference](https://github.com/BatchRouter/ExeWiz/blob/main/TERMINAL.md) · [Packaging guide](https://github.com/BatchRouter/ExeWiz/blob/main/docs/packaging.md)

## Troubleshooting {#troubleshooting}

- **Double-click does not open the package.** Open ExeWiz directly and select **Open package**. To register the launcher for your account, use **Enable double-click**.
- **The package requires a newer launcher.** Run `./ewiz --version` from the kit folder (`.\ewiz.exe --version` in PowerShell) and compare it with the version required by the package.
- **The launcher does not open on Linux.** Make sure you extracted the kit for your processor and started it in a graphical session. Use the [ExeWiz troubleshooting guide](https://github.com/BatchRouter/ExeWiz/blob/main/docs/troubleshooting.md) for platform-specific checks.
