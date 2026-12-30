## Install {#install}

{{online-installer}}

ShellWiz runs on Windows 11 x64 and has a Linux x64 preview. Exit any running ShellWiz taskbar before updating. On Windows, keep Explorer running and extract the entire ZIP into its own folder. The bundle includes FileWiz and KeyWiz. The Windows executables are unsigned.

{{packages}}

**Linux x64.** Choose the DEB, RPM or Arch package for your distribution. Try `shellwiz --try` in an X11 session for 15 minutes. The Linux preview was tested on Linux Mint 22.3. Wayland has only run in tests. See the [Linux instructions and limitations](https://github.com/BatchRouter/ShellWiz/blob/v0.1.21/docs/linux.md) before signing in. The .ewz package runs the Windows preview in its own window.

**Windows.** From the extracted folder, open the portable shell or run Setup for a per-user installation.

```powershell
.\ShellWiz.exe
# For a per-user installation, run this instead.
.\ShellWizSetup.exe
```

## Quick start {#quick-start}

1. Launch ShellWiz while Explorer is running. Your existing apps stay open.
2. Tap the **Windows key**, click Start or press **Ctrl+Alt+Space**. Tap the Windows key again to close it. Search for an app, a setting or an open window and press Enter to open it. Type `display`, for example, to go to the display settings or straight to the resolution. Press Ctrl+Enter to pin an app.
3. Right-click Start or empty space on the taskbar to open **Settings**. Under **Taskbar**, small drawings show each choice: Start at the taskbar or a launcher in the middle of the screen, with or without the Start button, centered or left, and three heights. Set the colors under **Themes**. Wallpaper and desktop widgets apply to the optional separate desktop.
4. Choose **Exit taskbar** in Settings to bring back the Windows taskbar. It is also in Desktop shortcuts: right-click the arrow next to Network.

## Recipes {#recipes}

### Try the taskbar in an ordinary window {#preview-window}

Open PowerShell in the extracted ZIP and run `.\ShellWiz.exe --preview`. Open the Start menu, search for FileWiz and find the Desktop shortcuts chevron. Open **Settings → Taskbar** to compare the layouts. Close the window or choose the exit action when finished. On the shared desktop, the normal launch places ShellWiz on your current Windows desktop.

### Switch windows and inspect the tray {#taskbar-controls}

On the shared desktop, open two windows of a supported app. Click its grouped taskbar button and use the arrow keys and Enter to choose by title. Hover for previews where Windows can supply them. Ctrl+click the group to cycle directly. Use a single-window button to minimize or restore that window.

Open the chevron next to Network and choose **Tray apps** for icons exposed by Windows or **Services** to search active services by name or process ID. Click the clock for the calendar, or the bell for Windows Notification Center. Windows automation availability and the current desktop determine which tray icons and previews can appear.

### Give compatible Wiz apps one palette {#theme}

Open **Settings → Themes** and select a palette. Compatible Wiz apps follow it as they run. Choose **Use each app’s original colors** to restore each product’s default. [Try the web palettes in DesignWiz](../designwiz/#quick-start).

### Show or hide settings borders {#settings-borders}

Open **Settings → Themes → Settings layout**. Turn off **Show settings borders** for a flatter sidebar, groups and Home tiles. Turn it back on to restore the default outlines. Search Settings for `borders` if you have trouble finding the switch.

Open [FileWiz](../filewiz/#settings-search) and compare the groups in its Settings window. Compatible apps follow this preference. An older build can keep its own style until you update it.

### Choose the icons ShellWiz displays {#icons}

Open **Settings → Icons** to switch between Wiz Sunset and Windows defaults. Wiz Sunset is the default and applies to recognized apps, files and folders in Start, taskbar groups, search and Wiz desktop shortcuts. Other apps use their native icons where available. To use an ICO on a Windows shortcut, see [Wiz Sunset icons in DesignWiz](../designwiz/#wiz-sunset).

ShellWiz matches running taskbar apps by their executable or Windows package identity. It checks Start menu shortcuts using the stored target or app ID. This allows apps such as Steam and packaged ChatGPT to use their matching Wiz Sunset icon when ShellWiz recognizes the installed app.

### Customize the right-click menu {#file-menus}

Right-click a file or folder in Start search, pinned items or recent results. ShellWiz and [FileWiz](../filewiz/#file-menus) read the same [ContextWiz profile](../contextwiz/#quick-start). Customize it in ContextWiz Studio and save. The commands you see depend on the platform, selection and installed programs.

### Open the process monitor from Desktop shortcuts {#taskwiz}

In **ShellWiz Setup**, select the optional **TaskWiz** download. Setup verifies the Windows x64 archive against its GitHub release digest before installing it alongside ShellWiz. Restart ShellWiz and choose **Desktop shortcuts → TaskWiz**. When TaskWiz is unavailable, the shortcut opens Windows Task Manager. [Launch and use TaskWiz](../taskwiz/#quick-start)

### Search the settings {#settings-search}

Right-click Start to open **Settings**, or press Ctrl+, when a ShellWiz window has focus. Press Ctrl+F and search for `clock`, `wallpaper` or `launcher`. Use the arrow keys to move through the matches. To change keyboard shortcuts, open **Shortcuts** and choose **Open KeyWiz**. The search in Start finds the same pages.

### Snap one window {#snap}

Open **Desktop shortcuts → Snap layouts** or press **Ctrl+Alt+Z**. Choose a region using the arrow keys and Enter, or click it. Press Escape to dismiss the picker.

## Reference {#reference}

- Setup installs the bundle to `%LOCALAPPDATA%\Programs\ShellWiz` and adds Start menu shortcuts. [Setup details](https://github.com/BatchRouter/ShellWiz#setup).
- The regular launch uses the existing desktop. `--preview` opens a demo in a normal window. See [desktop modes and their limits](https://github.com/BatchRouter/ShellWiz#how-the-shell-works).
- Use [KeyWiz](../keywiz/) to change shortcut bindings and [FileWiz](../filewiz/) to browse folders.
- For a source build, use native Windows x64, stable Rust and the Windows SDK resource compiler.

```powershell
git clone https://github.com/BatchRouter/ShellWiz.git
Set-Location ShellWiz
cargo build --release --locked --bins
.\target\release\shellwiz.exe --preview
```

### Open a normal preview window from a client {#mcp}

On Windows, start [McpWiz](../mcpwiz/#windows-desktop) with `--allow-desktop` and configure `--shellwiz` if needed. Call `shellwiz_preview` with `{}`. The preview opens as a normal window with the existing Windows desktop available.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.1.22** · **Start shortcuts in a Windows preview.** Click **Start** inside the window. The `--preview` and `--compact` modes leave the system shortcuts available to other apps.

- **The main taskbar is covered.** Open Desktop shortcuts and choose **Exit taskbar**. Moving to the primary display’s bottom edge can reveal the bar.
- **An app is missing from Search.** Check its Start menu registration. For file results, first configure a local index in [SearchWiz](../searchwiz/).
- **Trying an independent desktop.** Save work first and use **Ctrl+Alt+F11** to return to Windows. Keep the existing Explorer sign-in configuration.
