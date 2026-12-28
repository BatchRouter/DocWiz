## Install {#install}

{{online-installer}}

FileWiz is a preview for Windows 11 on x64 and ARM64 and for Linux x64. Run Setup to add it to the Start menu, or verify and extract the ZIP. It also comes in the [ShellWiz bundle](../shellwiz/#install).

{{packages}}

On Linux x64, install the DEB or RPM or extract the portable archive. Check the file against the SHA-256 manifest with `sha256sum`. Run `filewiz ~/Downloads` to open your downloads.

Open FileWiz from the Start menu. From the extracted ZIP, run it in your home folder or pass another folder by path.

```powershell
.\FileWiz.exe "$env:USERPROFILE\Downloads"
```

The Windows executable is unsigned.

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

### Set up your folder view {#settings-search}

Choose **Settings** or press Ctrl+,. Press Ctrl+F while Settings is open and search for `compact rows` or `hidden items`. **Appearance** controls the preview pane and row density. **Folders** has hidden items and the new-window action. Outside Settings, Ctrl+F filters filenames in the current folder.

### Preview a file while browsing {#preview}

Open the folder in a tab. Select a supported text or image file and press **Alt+P** to show the preview pane. Sort by name, type, modified date or size by clicking its column. Use the **View** menu to adjust row density and visibility of hidden items.

### Move between common locations {#places}

Use the left sidebar to jump to Windows folders, drives and favorites. Press **Alt+Up** for the parent folder, **Alt+Left** to go back and **Alt+Right** to go forward.

## Reference {#reference}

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

- **The filter misses a file in a subfolder.** The filter searches only the current folder. For indexed name search across folders, use [SearchWiz](../searchwiz/).
- **The preview pane is blank.** Pick a supported image or text file. You can still open other formats with the Windows file association.
