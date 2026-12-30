## Install {#install}

{{online-installer}}

KeyWiz is a preview for Windows 11 on x64 and ARM64 and for Linux x64. Run Setup to add it to the Start menu, or verify and extract the ZIP and open the unsigned executable. The [ShellWiz bundle](../shellwiz/#install) also includes KeyWiz.

{{packages}}

On Linux x64, install the DEB or RPM, make the AppImage executable, or extract the portable archive. Check the file against the SHA-256 manifest with `sha256sum`. Run `keywiz --self-check` to verify the program, then open `keywiz` to edit shortcuts. ShellWiz handles the actions.

```powershell
.\KeyWiz.exe
```

KeyWiz edits shortcuts independently. ShellWiz registers them and performs their actions.

### Verified installation scripts {#other-packages}

[Windows PowerShell](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.4/install.ps1) · [Linux shell](https://github.com/BatchRouter/KeyWiz/releases/download/v0.2.4/install.sh)

## Quick start {#quick-start}

1. Find an action using the search field. Try **Open FileWiz**.
2. Set a Ctrl+Alt key combination. Add Shift if the action needs another binding.
3. Choose **Save shortcuts**, then test the binding with ShellWiz running.

## Recipes {#recipes}

### Test a shortcut without changing an existing assignment {#test-binding}

With the ShellWiz bundle installed, open KeyWiz and filter for **Open FileWiz**. Record its current key before editing. Choose an available combination such as Ctrl+Alt+Shift+F, save, then switch away from KeyWiz and press the combination. FileWiz should open through ShellWiz. Restore the earlier binding if you were only testing.

For a conflict, choose a different key and save again. Inspect the registration status after saving. Close the background shortcut process through the **Behavior** setting if you only wanted shortcuts while ShellWiz is open.

### Keep shortcuts available with the taskbar closed {#background}

Open **Behavior**. With ShellWiz installed or beside KeyWiz, choose **Keep shortcuts available when ShellWiz is closed**, then save. This runs the ShellWiz shortcut process for your current session. Turn the option off and save to stop it.

### Find a shortcut or its status {#settings-search}

Press Ctrl+, or choose **Settings** to return to **Shortcuts**. Use Ctrl+F to search by action or key. Open **Behavior** for background options and registration status. Choose **Save shortcuts** after editing a binding.

### Change the outlines around settings groups {#settings-borders}

Open [ShellWiz settings](../shellwiz/#settings-borders) and go to **Themes → Settings layout**. **Show settings borders** starts on. When you turn it off, the outlines in KeyWiz disappear too. Your key assignments stay the same.

### Resolve a shortcut conflict {#conflicts}

Filter by the key combination or action name. Change the duplicate binding or choose **Unassigned** and save. Check the registration status when another app may already own the shortcut.

## Reference {#reference}

- Settings are stored in `%LOCALAPPDATA%\KeyWiz\shortcuts.json` and shared with ShellWiz.
- Windows retains its own shortcuts. [KeyWiz’s current commands and options](https://github.com/BatchRouter/KeyWiz#features).
- For a source build, use stable Rust, Visual Studio C++ Build Tools, and the Windows SDK.

```powershell
git clone https://github.com/BatchRouter/KeyWiz.git
Set-Location KeyWiz
cargo build --release --locked --bin keywiz
.\target\release\keywiz.exe
```

### Open the shortcut editor from a client {#mcp}

On Windows, start [McpWiz](../mcpwiz/#windows-desktop) with `--allow-desktop` and configure `--keywiz` if needed. Call `keywiz_open` with `{}`. Set and save the shortcut yourself in the editor.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.2.5** · **A saved shortcut shows Choose keys.** Select a combination that includes Ctrl, then choose **Save shortcuts**. You can keep the original key.

- **The action does not start.** Run ShellWiz or enable the background option, then check the registration status in KeyWiz.
- **The action selects the wrong app.** Check the saved binding and test the corresponding action from ShellWiz before changing more shortcuts.
