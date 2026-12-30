## Install {#install}

Choose a native installer from the table below. If you already have [ExeWiz](../exewiz/#install), open `StoreWiz-Setup.ewz` in it. Compare each file with its entry in the SHA-256 manifest for the same release.

StoreWiz supports x64 and ARM64 on Windows, macOS 11 or later and Linux with glibc 2.35 or later. For a per-user installation, review the [shell](https://github.com/BatchRouter/StoreWiz/releases/download/v0.2.1/install.sh) or [PowerShell](https://github.com/BatchRouter/StoreWiz/releases/download/v0.2.1/install.ps1) script first. The commands below use the scripts from v0.2.1. They download the latest version, verify the release checksums and add StoreWiz to your app menu.

On macOS and Linux, in a terminal:

<div data-install-command data-wiz-product="storewiz" data-wiz-os="cross-platform" data-wiz-method="script">

```sh
curl -fsSL https://github.com/BatchRouter/StoreWiz/releases/download/v0.2.1/install.sh | sh
```

</div>

On Windows, in PowerShell:

<div data-install-command data-wiz-product="storewiz" data-wiz-os="windows" data-wiz-method="script">

```powershell
irm https://github.com/BatchRouter/StoreWiz/releases/download/v0.2.1/install.ps1 | iex
```

</div>

StoreWiz opens and installs apps with [ExeWiz](../exewiz/). If ExeWiz is missing, StoreWiz gets the newest one by itself.

The [online library](https://batchrouter.github.io/StoreWiz/) links each app to its exact release and the installation options in StartWiz. Choose a native installer there if you prefer a system package. The ExeWiz listing provides a separate copy of the development tools. StoreWiz manages its own launcher automatically. The CoreWiz package opens an offline source viewer.

Try [MailWiz](../mailwiz/#quick-start) in an empty demo session before connecting any accounts. Look for its developer preview label. The [LoginWiz recovery guide](../loginwiz/#recovery) covers isolated virtual machines. A sign-in prototype can lock out a computer.

{{packages}}

These builds are unsigned. Windows or macOS may display a warning. Linux also requires OpenGL and `curl`.

## Quick start {#quick-start}

1. Open StoreWiz. **Discover** lists the apps that run on your computer.
2. Type a few letters to find an app. To install two at once, select **CopyWiz** and **ZipWiz** if they are available for this computer.
3. Choose **Review installs** for a selection or **Install** for one app. Check each publisher, version and package address before confirming.
4. Follow the queue until each installation finishes. Choose **Open** to start the app.

## Recipes {#recipes}

### Review several apps in a terminal {#terminal-picker}

In a terminal with `storewiz` on PATH, list the apps and check which packages match your computer. Both commands leave your installed apps alone.

```sh
storewiz --list
storewiz --dry-run CopyWiz ZipWiz
```

For an interactive selection, run `storewiz --terminal` or `storewiz --plain`. Enter app numbers separated by spaces. Press Enter at the empty selection prompt to cancel. Review the packages, then type `yes` to install. Any other answer cancels.

On Windows, keep PowerShell connected while StoreWiz prompts for input. This example uses the per-user Windows installer’s default path.

```powershell
Start-Process -Wait -NoNewWindow -FilePath "$env:LOCALAPPDATA\Programs\StoreWiz\storewiz.exe" -ArgumentList '--terminal'
```

The terminal picker uses the default BatchRouter library. It requires a connection for interactive installation. Use the desktop window to update or remove apps and manage extra libraries.

### Update your apps {#update-apps}

Open **Updates** to see the apps that have a newer version, with a button for one app or for all of them.

ExeWiz does not replace an installed unsigned app with another file. For those apps StoreWiz shows the publisher and the address, asks you, removes the old version and installs the new one. If the new version fails, StoreWiz puts the old one back. If that fails too, it keeps the file of the old version and says where it is.

### Remove an app {#remove-app}

Open **Installed**, find the app and remove it. This list also shows apps that you installed from a `.ewz` file without StoreWiz.

### Add another library {#add-library}

A library is an `index.json` file on a web server. Open **Libraries**, paste its HTTPS address and choose **Add**. When two libraries list the same app, the one higher in the list takes priority.

Add only libraries you trust. Each publisher controls the software offered there. Only the standard library can list BatchRouter apps.

### Offer your own app {#add-app}

Pack your program as a `.ewz` file with [ExeWiz](../exewiz/), publish the file at an https address and send a pull request with two small files: the entry and an icon. The [step by step guide](https://github.com/BatchRouter/StoreWiz/blob/main/docs/add-an-app.md) has an example. For a library of your own, see the [library format](https://github.com/BatchRouter/StoreWiz/blob/main/docs/library-format.md).

## Reference {#reference}

### Keyboard {#keyboard}

| Key | What it does |
| --- | --- |
| Any letter, or **Ctrl+F** | Search |
| **↑** and **↓** | Move through the list |
| **Enter** | Open the page of the app |
| **Esc** | Go back, or clear the search |
| **F5** | Get the list again |

### Know what is checked {#checks}

StoreWiz compares the size and the SHA-256 of every download with the library. ExeWiz then reads the package, and its id and version have to match the entry. A file that fails a check is deleted, and nothing is installed.

A listing means that the file is the one that was reviewed. It is not a promise that the program is safe. The apps you install run with your own rights.

### Update StoreWiz and ExeWiz {#self-update}

StoreWiz updates the ExeWiz that it set up. It leaves an ExeWiz from a Linux package alone and tells you about the new version. StoreWiz offers an update of itself when you installed it with ExeWiz. In all other cases, run the install command again.

[StoreWiz source and release notes](https://github.com/BatchRouter/StoreWiz/releases/tag/v0.2.1)

## Troubleshooting {#troubleshooting}

- **Unreleased 0.2.2** · **The ExeWiz update stops.** Check that the release has exactly one stable installer for your operating system and processor. StoreWiz skips preview installers and ambiguous matches. A change to version build metadata alone does not trigger an update.

- **StoreWiz reports an old list.** Check your connection and press **F5**. The store can display the last saved list offline. Installs and updates require a list no more than seven days old.
- **An app is missing from the list.** It may not have a package for your system or processor. The [library page](https://batchrouter.github.io/StoreWiz/) shows the systems of every app.
- **The window stays open when you close it.** An app is being installed or removed. The window closes when that step has ended.
- **Which version do I have?** Run `storewiz --version` on Linux. On Windows look under Installed apps, and on macOS choose **Get Info** on StoreWiz in Finder.
