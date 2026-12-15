## Install {#install}

ExeWiz 0.4.0 is a **developer preview**. Choose a native kit for your system. Each kit contains the desktop launcher, the `ewiz` CLI, examples and the offline handbook.

| Platform | Native launcher kit |
| --- | --- |
| Windows x64 | [ExeWiz ZIP](https://github.com/BatchRouter/ExeWiz/releases/download/v0.4.0/ExeWiz-0.4.0-windows-x64.zip) |
| Linux x64 | [ExeWiz tarball](https://github.com/BatchRouter/ExeWiz/releases/download/v0.4.0/ExeWiz-0.4.0-linux-x64.tar.gz) |

Compare the download with the matching filename in [SHA256SUMS](https://github.com/BatchRouter/ExeWiz/releases/download/v0.4.0/SHA256SUMS). The preview kits are unsigned. Keep your system's security checks enabled. macOS and ARM64 launcher builds still need native testing, including Finder launch on macOS. See the [macOS test plan](https://github.com/BatchRouter/ExeWiz/blob/main/docs/macos-testing.md).

**Windows PowerShell**

```powershell
Get-FileHash .\ExeWiz-0.4.0-windows-x64.zip -Algorithm SHA256
```

**Linux**

```sh
sha256sum ./ExeWiz-0.4.0-linux-x64.tar.gz
```

After the hash matches, extract the archive to a new folder. In that folder, launch `ExeWiz.exe` on Windows or `./ExeWiz` in a graphical Linux session.

## Quick start {#quick-start}

Select **Open package** and open the kit's `Orbit.ewz` example. Choose **Enable double-click** if you want to open packages with this launcher from your file manager. To install Wiz tools, use the same **Open package** action with a [StartWiz or tool online installer](../startwiz/#install), then review and confirm the selection in StartWiz.

## Recipes {#recipes}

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

[Website](https://batchrouter.github.io/ExeWiz/) · [Release notes](https://github.com/BatchRouter/ExeWiz/releases/tag/v0.4.0) · [Offline handbook](https://github.com/BatchRouter/ExeWiz/releases/download/v0.4.0/ExeWiz-Manual.html) · [CLI reference](https://github.com/BatchRouter/ExeWiz/blob/main/TERMINAL.md) · [Packaging guide](https://github.com/BatchRouter/ExeWiz/blob/main/docs/packaging.md)

## Troubleshooting {#troubleshooting}

- **Double-click does not open the package.** Open ExeWiz directly and select **Open package**. To register the launcher for your account, use **Enable double-click**.
- **The package requires a newer launcher.** Run `./ewiz --version` from the kit folder (`.\ewiz.exe --version` in PowerShell) and compare it with the version required by the package.
- **The launcher does not open on Linux.** Make sure you extracted the native x64 kit and started it in a graphical session. Use the [ExeWiz troubleshooting guide](https://github.com/BatchRouter/ExeWiz/blob/main/docs/troubleshooting.md) for platform-specific checks.
