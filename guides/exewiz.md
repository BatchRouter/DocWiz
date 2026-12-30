## Install {#install}

ExeWiz 0.5.6 is a **developer preview**. Choose the installer for your operating system and processor, or the launcher kit to use ExeWiz without installing it. Each kit contains the desktop launcher, the `ewiz` CLI, examples and the offline handbook.

| Platform | Installer | Launcher kit |
| --- | --- | --- |
| Windows x64 | [Setup](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-windows-x64-setup.exe) | [ZIP](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-windows-x64.zip) |
| Windows ARM64 | [Setup](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-windows-arm64-setup.exe) | [ZIP](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-windows-arm64.zip) |
| Linux x64 | [DEB](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-linux-x64.deb) · [RPM](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-linux-x64.rpm) | [Tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-linux-x64.tar.gz) |
| Linux ARM64 | [DEB](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-linux-arm64.deb) · [RPM](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-linux-arm64.rpm) | [Tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-linux-arm64.tar.gz) |
| macOS Intel (x64) | [DMG](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-macos-x64.dmg) | [Tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-macos-x64.tar.gz) |
| macOS Apple silicon (ARM64) | [DMG](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-macos-arm64.dmg) | [Tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-0.5.6-macos-arm64.tar.gz) |

To install from a terminal, download [install.sh](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/install.sh) for Linux and macOS or [install.ps1](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/install.ps1) for Windows and run it. Both compare the download with the checksum list.

Compare the download with the matching filename in [SHA256SUMS](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/SHA256SUMS). Windows and Linux previews are unsigned. macOS previews use ad-hoc signing and lack Apple notarization. Keep your system's security protections enabled. Finder launch and file association verification are pending. See the [macOS test plan](https://github.com/BatchRouter/ExeWiz/blob/main/docs/macos-testing.md).

Use the command for your platform and substitute the filename you downloaded.

**Windows PowerShell**

```powershell
Get-FileHash .\ExeWiz-0.5.6-windows-x64.zip -Algorithm SHA256
```

**Linux**

```sh
sha256sum ./ExeWiz-0.5.6-linux-x64.tar.gz
```

**macOS**

```sh
shasum -a 256 ./ExeWiz-0.5.6-macos-arm64.tar.gz
```

After the hash matches, run the installer. If you chose the kit, extract it to a new folder. In that folder, open `ExeWiz.exe` on Windows, run `./ExeWiz` in a graphical Linux session, or open `ExeWiz.app` on macOS.

[Setup for existing ExeWiz users](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-Setup.ewz) · [Research archive](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-Research.zip)

## Quick start {#quick-start}

Select **Open package** and open the kit's `Orbit.ewz` example. Choose **Enable double-click** if you want to open packages with this launcher from your file manager. To install several Wiz tools together, open the verified [StoreWiz setup package](../storewiz/#install) with **Open package**. Check each publisher and version before approving your selection.

StoreWiz shows compatible apps for your system. It can also set up the ExeWiz launcher when you use a native StoreWiz installer.

## Recipes {#recipes}

### Verify and open an offline Wiz app {#offline-app}

Use the `Orbit.ewz` example in the verified launcher kit. From the extracted kit directory, inspect the manifest and check the package without launching it. In PowerShell, use `.\ewiz.exe` in place of `./ewiz`.

```sh
./ewiz inspect Orbit.ewz
./ewiz test Orbit.ewz
```

Open the file with the ExeWiz desktop launcher, review the package and approve the launch. The example runs offline. [StoreWiz](../storewiz/#install) needs a network connection to download new apps.

### Package native builds for supported targets {#platform-specific}

For your own native app, use `ewiz init recipe.json --native` to create a template. Fill in an existing build folder and executable entry for each architecture you support. Remove template rows that you cannot supply. Pack the app with extraction testing, then inspect the resulting archive.

```sh
./ewiz pack recipe.json -o MyApp.ewz --platform-specific --test
./ewiz inspect MyApp.ewz
```

`--platform-specific` in ExeWiz 0.5.6 selects the format that can carry a native subset. A portable recipe uses one portable build. A full multi-platform native recipe can still use all six targets. Choose a new output file outside the source folders and test launch on the systems you advertise.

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

[Website](https://batchrouter.github.io/ExeWiz/) · [Release notes](https://github.com/BatchRouter/ExeWiz/releases/tag/v0.5.6) · [Offline handbook](https://github.com/BatchRouter/ExeWiz/releases/download/v0.5.6/ExeWiz-Manual.html) · [CLI reference](https://github.com/BatchRouter/ExeWiz/blob/main/TERMINAL.md) · [Packaging guide](https://github.com/BatchRouter/ExeWiz/blob/main/docs/packaging.md)

## Troubleshooting {#troubleshooting}

- **Double-click does not open the package.** Open ExeWiz directly and select **Open package**. To register the launcher for your account, use **Enable double-click**.
- **The package requires a newer launcher.** Run `./ewiz --version` from the kit folder (`.\ewiz.exe --version` in PowerShell) and compare it with the version required by the package.
- **The launcher does not open on Linux.** Make sure you extracted the kit for your processor and started it in a graphical session. Use the [ExeWiz troubleshooting guide](https://github.com/BatchRouter/ExeWiz/blob/main/docs/troubleshooting.md) for platform-specific checks.
