## Install {#install}

{{online-installer}}

FileWiz runs on Windows 11 (x64 or ARM64) and Linux x64. Run Setup to add it to the Start menu, or verify and extract the ZIP. It also comes in the [ShellWiz bundle](../shellwiz/#install).

{{packages}}

On Linux x64, install the DEB or RPM, make the AppImage executable or extract the portable archive. Check the file against the SHA-256 manifest with `sha256sum`. Run `filewiz ~/Downloads` to open your downloads.

Open FileWiz from the Start menu. From the extracted ZIP, run it in your home folder or pass another folder by path.

```powershell
.\FileWiz.exe "$env:USERPROFILE\Downloads"
```

Windows builds are unsigned.

### Verified installation scripts {#other-packages}

[Windows PowerShell](https://github.com/BatchRouter/FileWiz/releases/download/v0.3.2/install.ps1) · [Linux shell](https://github.com/BatchRouter/FileWiz/releases/download/v0.3.2/install.sh)

## Quick start {#quick-start}

Use **Ctrl+T** to open a tab or **Ctrl+L** to enter a folder path. Browse with independent Back and Forward history in each tab. Use **Ctrl+F** to filter names in the current folder.

## Recipes {#recipes}

### Preview and copy a scratch file {#sample-files}

With FileWiz extracted, create a scratch folder and launch the app there.

```powershell
$demo = Join-Path $env:TEMP ('filewiz-demo-' + [guid]::NewGuid())
New-Item -ItemType Directory $demo, (Join-Path $demo 'Copied')
Set-Content -Path (Join-Path $demo 'note.txt') -Value 'FileWiz preview example'
.\FileWiz.exe $demo
```

Select `note.txt`, press Alt+P and read the text in the preview. Copy it with Ctrl+C. Open `Copied`, paste with Ctrl+V and press F5 if the new row has yet to appear. Use Alt+Up to return to the parent. Use Ctrl+T to compare the two folders in separate tabs and Ctrl+Tab to switch between them.

### Compare folders and track a copy {#dual-panes}

1. Press **Ctrl+Shift+S** to show both panes. Open a different folder in each pane and use **F6** to switch focus.
2. Drag a sample file into the other pane. Check the destination before confirming the copy.
3. Press **Ctrl+J** to follow the transfer. Check the copy before removing the original. Press **Ctrl+Shift+S** again to return to a single pane.

### Customize a file’s right-click menu {#file-menus}

Right-click a file or folder to see the actions for that selection. On Windows, choose **More actions** for shell extensions. To change the layout, test and save a [ContextWiz profile](../contextwiz/#quick-start). FileWiz includes the menu engine. The standalone editor is optional.

### Set up your folder view {#settings-search}

Choose **Settings** or press Ctrl+,. Press Ctrl+F while Settings is open and search for `compact rows` or `hidden items`. **Appearance** controls the preview pane and row density. **Folders** has hidden items and the new-window action. Outside Settings, Ctrl+F filters filenames in the current folder.

In [ShellWiz → Themes](../shellwiz/#settings-borders), turn **Show settings borders** on or off to change the outlines around groups in FileWiz settings.

### Preview a file while browsing {#preview}

Open the folder in a tab. Select a supported text or image file and press **Alt+P** to show the preview pane. Sort by name, type, modified date or size by clicking its column. Use the **View** menu to adjust row density and visibility of hidden items.

### Move between common locations {#places}

Use the left sidebar to jump to Windows folders, drives and favorites. Press **Alt+Up** for the parent folder, **Alt+Left** to go back and **Alt+Right** to go forward.

## Reference {#reference}

- **F3** searches files. **Ctrl+Shift+P** opens the command palette. **Ctrl+Shift+T** tags the selection.

- **Ctrl+W** closes a tab. **Ctrl+N** opens a new FileWiz window. **F5** refreshes a folder.
- **F2** renames the selected item. **Ctrl+Shift+N** creates a folder. **Delete** asks before sending the selection to the Recycle Bin.
- Preferences are in `%LOCALAPPDATA%\FileWiz`. [Product documentation](https://github.com/BatchRouter/FileWiz#features).
- For a source build, use Rust 1.92 or newer and the Windows SDK resource compiler.

```powershell
git clone https://github.com/BatchRouter/FileWiz.git
Set-Location FileWiz
cargo build --release --locked
.\target\release\filewiz.exe
```

### Open a workspace folder for review {#mcp}

On Windows, start [McpWiz](../mcpwiz/#windows-desktop) with `--allow-desktop` and configure `--filewiz` if the executable is outside PATH. Call `filewiz_open` with `{"path":"notes"}` for an existing workspace folder. This opens a FileWiz window for you to use.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.3.3** · **You stop a copy during a name conflict.** FileWiz checks for **Stop** before asking Windows to continue or retrying the final placement. Files already copied stay in place. Review the destination before starting another copy.

- **The filter misses a file in a subfolder.** The filter searches only the current folder. For indexed name search across folders, use [SearchWiz](../searchwiz/).
- **The preview pane is blank.** Pick a supported image or text file. You can still open other formats with the Windows file association.
