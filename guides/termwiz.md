## Install {#install}

TermWiz runs PowerShell, WSL, Bash and other command-line programs in one window. Choose x64 or ARM64 on Windows and Linux. The Mac installers work on both Apple silicon and Intel Macs.

{{online-installer}}

{{packages}}

The Windows and Linux files are unsigned. The Mac app is ad hoc signed and not notarized by Apple, so Gatekeeper may block it. Compare the checksum before you open a file.

- **Windows.** Use Setup for your processor, or extract the ZIP and open `termwiz.exe`. You need a current Windows 10 or Windows 11 with ConPTY.
- **Linux.** Install the DEB or RPM for your distribution, make the AppImage executable, or extract the archive and run `./termwiz` in the extracted folder. You need glibc 2.35 or later, a graphical session and OpenGL.
- **macOS.** Open the DMG or PKG, or extract the archive for your processor and move `TermWiz.app` to Applications.
- **ExeWiz.** `TermWiz-Setup.ewz` needs ExeWiz 0.5.0 or later. You can also run `ewiz install TermWiz-Setup.ewz`.

### Install with a script {#install-script}

On Windows, download `install.ps1` from the table above. Check its SHA-256 against the release manifest. From that folder run `.\install.ps1 -Version v0.1.4` in PowerShell.

On macOS and Linux, the script downloads the archive for your system and checks its SHA-256. It installs to `~/.local/bin/termwiz` on Linux or `~/Applications/TermWiz.app` on a Mac. It stops if TermWiz is already there. Download it, compare it with the checksum list, then run it.

<div data-install-command data-wiz-product="termwiz" data-wiz-os="cross-platform" data-wiz-method="script">

```sh
curl -fsSLO https://github.com/BatchRouter/TermWiz/releases/download/v0.1.4/install.sh
sh install.sh --version v0.1.4
```

</div>

## Quick start {#quick-start}

1. Open TermWiz. A tab starts with your default shell.
2. Open the shell picker next to **New tab** and choose another program. Its grid icon opens it beside the current shell instead.
3. Press **Ctrl+Shift+E** to split to the right, or **Ctrl+Shift+O** to split below. On a Mac, use **Command** instead of **Ctrl**.
4. Press **Ctrl+Shift+P** to search all commands.

## Recipes {#recipes}

### Choose and add shells {#profiles}

TermWiz finds installed shells, and WSL distributions on Windows. Open **Settings → Profiles** to set the default for new tabs, copy a found profile or add your own program. Give the full path to the program and one argument in each field. A profile can also have a starting folder, environment variables and a color.

Profile variables are stored as plain text. Do not put passwords or keys in them. Only add programs you trust.

### Arrange panes {#panes}

A tab holds up to four panes. Drag the main divider to resize them. The **Split** button, shown when the window is wide enough, and Commands can rotate the split, make the panes equal, zoom one pane or close it.

### Find and copy output {#find}

Press **Ctrl+Shift+F** to search the scrollback. You can match case, whole words or a regular expression. Press **Ctrl+Shift+G** for quick copy, which lists addresses, paths and hashes found in the output. Press **Ctrl+Shift+S** to save the output of a pane as a text file.

### Save a workspace {#workspaces}

Choose **Save workspace** in Commands to keep the tab names and pane layout. Open it again from Commands or **Settings → Workspaces**. It starts new shells. Running programs, command history and current folders are not restored.

### Change the look {#appearance}

**Settings → Colors** changes the terminal colors. **Settings → Text & cursor** changes the font and cursor. **Settings → Window** controls the window, including the light mode, corners and borders that other Wiz apps also use.

## Reference {#reference}

### Keyboard shortcuts {#keyboard}

On a Mac, use **Command** where this table says **Ctrl**, except where noted.

| Keys | What it does |
| --- | --- |
| **Ctrl+Shift+T** | New tab |
| **Ctrl+Shift+W** | Close the pane, or the tab if it has one pane |
| **Ctrl+Shift+D** / **Y** | Duplicate the tab / reopen a closed tab |
| **Ctrl+Shift+N** | Rename the tab |
| **Ctrl+Shift+E** / **O** | Split right / below |
| **Ctrl+Shift+J** / **K** | Next / previous pane |
| **Ctrl+Shift+Z** | Zoom the pane |
| **Ctrl+Tab**, **Ctrl+Shift+Tab** | Next or previous tab (Windows and Linux) |
| **Ctrl+1** to **9** | Go to a tab |
| **Ctrl+Shift+P** | Commands |
| **Ctrl+Shift+F** / **G** | Find / quick copy |
| **Ctrl+Shift+C** / **V** | Copy / paste (**Command+C** / **V** on a Mac) |
| **Ctrl+Shift+I** | Lock input to the pane |
| **Ctrl+Shift+M** | Focus mode. **Esc** leaves it |
| **Ctrl+,** | Settings |
| **Ctrl+Plus**, **Ctrl+Minus**, **Ctrl+0** | Larger, smaller or normal text |
| **Shift+Page Up** / **Page Down** | Scroll one page |
| **F11** | Full screen |

On Windows and Linux, **Ctrl+C** copies when text is selected. Otherwise it interrupts the program. Change the keys of the Ctrl+Shift commands in **Settings → Shortcuts**.

### Command line {#command-line}

Use one of these at a time.

| Command | What it does |
| --- | --- |
| `termwiz FOLDER` | Open the default shell in a folder |
| `termwiz --profile NAME` | Open a profile by name |
| `termwiz --list-profiles` | List found and saved profiles |
| `termwiz --version` | Show the version |

Put a name with spaces in quotes, as in `termwiz --profile "Command Prompt"`. The Windows app has no console of its own, so pipe its text output, for example `.\termwiz.exe --list-profiles | Out-String`.

### Data and safety {#data}

TermWiz has no telemetry and no account, and it does not write transcripts by itself. Your shell can still keep its own history. Settings, profiles, snippets and workspaces are stored on your computer as plain text. **Settings → About** shows the file. A shell runs with your own permissions. TermWiz asks before a paste with several lines or control characters, unless you turn that off. [Security notes](https://github.com/BatchRouter/TermWiz/blob/v0.1.4/SECURITY.md)

[TermWiz features](https://github.com/BatchRouter/TermWiz/blob/v0.1.4/docs/features.md) · [TermWiz source and release notes](https://github.com/BatchRouter/TermWiz/releases/tag/v0.1.4)

## Troubleshooting {#troubleshooting}

- **Unreleased 0.1.5** · **A profile or folder is unavailable.** The error pane starts no shell. Run `termwiz --list-profiles` and retry with the exact profile name and an existing folder. Choose **New tab** for the default shell. Duplicate, Reopen and workspace saves skip inactive panes. If all panes failed to start, saving keeps the previous workspace layout.

- **Two windows changed the same setting or list.** TermWiz keeps the first save and warns the other window. Copy your unsaved edits before reopening that window. Compare the saved value and reapply your edit. Different options save independently. Profiles and the default shell are saved together.

- **A shell is missing.** Choose **Settings → Profiles → Rescan**, or add the program with its full path.
- **A workspace will not open.** One of its profiles is missing or has another name. Add that profile again.
- **A fifth pane does not open.** A tab holds four panes. Open another tab.
- **Mouse selection does not work in a program.** The program is using the mouse. Hold **Shift** while you select.
- **Settings cannot be saved.** TermWiz could not read the settings file and left it as it is. Check the file shown in **Settings → About**, then restart.
