## Install {#install}

NoteWiz works offline. You can try the [browser demo](https://batchrouter.github.io/NoteWiz/) first. Reloading the demo clears your edits. The desktop app saves Markdown files in a folder on your computer.

{{online-installer}}

{{packages}}

- **Windows x64 or ARM64.** Run Setup for your processor and open **NoteWiz** from Start. For a portable copy, extract the ZIP and open `notewiz.exe`.
- **macOS 11 or later.** Use the universal DMG or PKG, or extract the archive for your Mac’s processor.
- **Linux x64 or ARM64.** Install the DEB or RPM, make the AppImage executable or extract the archive and run `./notewiz` in a graphical session.
- **ExeWiz.** Open `NoteWiz-Setup.ewz` with [ExeWiz](../exewiz/#install) and choose **Install**.

### Install for your account {#scripts}

Download the script for your system from the table above. Read it and compare its SHA-256 with the manifest for this release. From the download folder, run the matching command. The script downloads the app and verifies its checksum.

**Windows PowerShell**

```powershell
.\install.ps1 -Version v0.2.3
```

**macOS or Linux terminal**

```sh
sh install.sh --version v0.2.3
```

Open `~/Applications/NoteWiz.app` on macOS or run `~/.local/bin/notewiz` on Linux. On Windows, the app goes in `%LOCALAPPDATA%\Programs\NoteWiz`.

## Quick start {#quick-start}

A *vault* is the folder holding your notes. NoteWiz creates a `NoteWiz` folder under your home folder on first use. Open **Welcome.md** there. On a Mac, use **Command** wherever this guide says **Ctrl**.

1. Press **Ctrl+N**, enter `Projects/Garden` and write `Plant basil by the window.` Press **Ctrl+S**. You now have a file named `Projects/Garden.md`.
2. Press **Ctrl+D** for today’s note. Type `Water the [[Projects/Garden]] seedlings. #garden` and save.
3. Press **Ctrl+E** to enter reading view. Follow **Projects/Garden**.
4. Open **Note details**. Under **Backlinks**, choose today’s note to return to your reminder.

## Recipes {#recipes}

### Open a folder of existing notes {#vault}

Choose **Settings → Vault → Open another folder**. Select the folder that should act as the root of your notes. NoteWiz remembers that choice. Make a separate backup before editing an existing collection.

To open another vault for one session, pass an existing folder to the app. For example, on Linux after a script install, open the starter vault with this command.

```sh
~/.local/bin/notewiz "$HOME/NoteWiz"
```

### Find an idea again {#search}

Press **Ctrl+O** and enter `#gar` to find tags starting with those letters. Open a result and press **Ctrl+G** for the graph. Hover over a dot to see its path and click to open the note.

Use `[[Projects/Garden|planting plan]]` to display a different link label. If several folders have a note named Garden, `[[/Projects/Garden]]` starts the search at the vault root.

### Restore a deleted note {#restore}

1. Open **Settings → Vault → History & trash**. Choose **Trash** for deleted notes or **Version history** for earlier edits.
2. Find the note and preview the version you want.
3. Enter a new name and choose **Restore copy**. Compare the copy with your current work before replacing anything.

### Sync two computers {#sync}

Back up the vault first. Sync carries edits and deletions in both directions. Local notes remain readable on disk. NoteWiz encrypts the cloud copy before uploading it.

1. On the first computer, open **Settings → Accounts & sync**. Connect Google Drive or a dedicated private GitHub repository named `notewiz-vault` using the [account guide](https://github.com/BatchRouter/NoteWiz/blob/v0.2.3/CLOUD.md).
2. Choose **Set up sync** and verify **This folder**. For a new vault, choose **New vault → Generate recovery key**. Store the key outside the vault before choosing **Unlock and sync**.
3. On the second computer, open an empty folder. Connect the same provider account and choose **Use existing key**. Enter the original key, then choose **Unlock and sync**.
4. Wait for the notes to appear. Use **Sync now** before switching devices or enable **Automatic sync** while the vault is open.

Each provider account has one cloud vault. NoteWiz cannot reset a lost recovery key. Back up the entire local folder, including hidden files. Trash and history stay on the original device. After restoring a note, finish a sync. If the folder goes missing later, check that the vault is available and retry before approving any cloud removals.

## Reference {#reference}

| To do this | Shortcut |
| --- | --- |
| Find a command | Ctrl+P |
| Create a note | Ctrl+N |
| Open today’s note | Ctrl+D |
| Search your vault | Ctrl+O |
| Switch between reading and editing | Ctrl+E |
| Open the graph | Ctrl+G |
| Paste an image into a note | Ctrl+Shift+V |
| Open settings | Ctrl+, |

The [feature guide](https://github.com/BatchRouter/NoteWiz/blob/v0.2.3/docs/features.md) covers attachments, link updates and keyboard shortcuts.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.2.4** · **Sync asks about a restored note.** After a successful sync, an older Trash entry no longer authorizes removal of the restored note, even if its contents stayed the same. If Trash and the previous sync have the same timestamp, NoteWiz asks you to review the removal. Check for a disconnected or missing folder before approving any change.

- **A link opens the wrong note.** Use a path from the vault root. Check the preview under **Rename or move** before changing a filename.
- **Another program edited the same note.** Save a separate copy of your edits before reloading the vault.
- **Two devices changed a note.** Open **Review sync conflicts** from the command palette. Compare both copies under `Conflicts/` before choosing **Edit a merge** and **Save merged note**.
- **Sync paused.** Open **Settings → Accounts & sync**. Check the provider, vault folder and every note name marked for removal. A single missing note can pause sync. Choose **Keep cloud notes** to cancel and turn off automatic sync. If the file is missing by mistake, restore your backup into a fresh folder and inspect it there. Confirm removals only after opening the backup and checking each name. If the plan changes, review the list again.
