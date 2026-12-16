## Install {#install}

{{online-installer}}

ShellWiz is a preview for Windows 11 x64. Keep Explorer running and extract the entire ZIP into its own folder. The bundle includes FileWiz and KeyWiz. The preview executables are unsigned.

{{packages}}

From the extracted folder, open the portable shell or run Setup for a per-user installation.

```powershell
.\ShellWiz.exe
# For a per-user installation, run this instead.
.\ShellWizSetup.exe
```

## Quick start {#quick-start}

1. Launch ShellWiz while Explorer is running. Your existing apps stay open.
2. Tap the **Windows key**, click Start or press **Ctrl+Alt+Space**. Tap the Windows key again to close Wiz Start. Search for an app and press Enter to launch it. Press Ctrl+Enter to pin a result.
3. Right-click Start or empty space on the taskbar and choose **Personalization**. Choose Tiles, Spark or Wiz, then set the alignment and theme. Wallpaper and desktop widgets apply to the optional separate desktop.
4. Open Desktop shortcuts using the chevron and choose **Exit ShellWiz** to reveal the regular taskbar.

## Recipes {#recipes}

### Try the taskbar in an ordinary window {#preview-window}

Open PowerShell in the extracted ZIP and run `.\ShellWiz.exe --preview`. Open the Start menu, search for FileWiz and find the Desktop shortcuts chevron. Open **Personalization** to compare the layout styles. Close the window or choose the exit action when finished. On the shared desktop, the normal launch places ShellWiz on your current Windows desktop.

### Switch windows and inspect the tray {#taskbar-controls}

On the shared desktop, open two windows of a supported app. Click its grouped taskbar button and use the arrow keys and Enter to choose by title. Hover for previews where Windows can supply them. Ctrl+click the group to cycle directly. Use a single-window button to minimize or restore that window.

Open the chevron next to Network and choose **Tray apps** for icons exposed by Windows or **Services** to search active services by name or process ID. Click the clock for the calendar, or the bell for Windows Notification Center. Windows automation availability and the current desktop determine which tray icons and previews can appear.

### Give compatible Wiz apps one palette {#theme}

Open **Personalization → Themes** and select a palette. Compatible Wiz apps follow it as they run. Choose **Use each app’s original colors** to restore each product’s default. [Try the web palettes in DesignWiz](../designwiz/#quick-start).

### Choose the icons ShellWiz displays {#icons}

Open **Personalization → Icons** to switch between Wiz Sunset and Windows defaults. Wiz Sunset is the default and applies to recognized apps, files and folders in Start, taskbar groups, search and Wiz desktop shortcuts. Other apps use their native icons where available. To use an ICO on a Windows shortcut, see [Wiz Sunset icons in DesignWiz](../designwiz/#wiz-sunset).

ShellWiz 0.1.13 matches running taskbar apps by their executable or Windows package identity. It checks Start menu shortcuts using the stored target or app ID. This allows apps such as Steam and packaged ChatGPT to use their matching Wiz Sunset icon when ShellWiz recognizes the installed app.

### Open the process monitor from Desktop shortcuts {#taskwiz}

In **ShellWiz Setup**, select the optional **TaskWiz** download. Setup verifies the Windows x64 archive against its GitHub release digest before installing it alongside ShellWiz. Restart ShellWiz and choose **Desktop shortcuts → TaskWiz**. When TaskWiz is unavailable, the shortcut opens Windows Task Manager. [Launch and use TaskWiz](../taskwiz/#quick-start)

### Search personalization settings {#settings-search}

Right-click Start and choose **Personalization**, or press Ctrl+, when ShellWiz has focus. Press Ctrl+F and search for `clock`, `wallpaper` or `shortcut`. Use the arrow keys to navigate matches. **More settings** opens KeyWiz for shortcut editing.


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

- **The main taskbar is covered.** Open Desktop shortcuts and choose **Exit ShellWiz**. Moving to the primary display’s bottom edge can reveal the bar.
- **An app is missing from Search.** Check its Start menu registration. For file results, first configure a local index in [SearchWiz](../searchwiz/).
- **Trying an independent desktop.** Save work first and use **Ctrl+Alt+F11** to return to Windows. Keep the existing Explorer sign-in configuration.
