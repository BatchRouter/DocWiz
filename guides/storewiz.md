## Install {#install}

{{online-installer}}

[Get the latest StoreWiz release](https://github.com/BatchRouter/StoreWiz/releases/latest). The offline examples in this guide use v0.1.1. Always use the checksums from the release you download.

StoreWiz runs on Windows, macOS 11 or later and Linux with glibc 2.35 or later, on x64 and ARM64 computers. The install commands need no administrator rights. They get the newest version, compare it with the SHA-256 list of its release and add StoreWiz to your app menu.

On macOS and Linux, in a terminal:

<div data-install-command data-wiz-product="storewiz" data-wiz-os="cross-platform" data-wiz-method="script">

```sh
curl -fsSL https://github.com/BatchRouter/StoreWiz/releases/download/v0.1.1/install.sh | sh
```

</div>

On Windows, in PowerShell:

<div data-install-command data-wiz-product="storewiz" data-wiz-os="windows" data-wiz-method="script">

```powershell
irm https://github.com/BatchRouter/StoreWiz/releases/download/v0.1.1/install.ps1 | iex
```

</div>

StoreWiz opens and installs apps with [ExeWiz](../exewiz/). If ExeWiz is missing, StoreWiz gets the newest one by itself.

The [online library](https://batchrouter.github.io/StoreWiz/) links each app to its exact release and the installation options in StartWiz. Choose a native installer there if you prefer a system package. The ExeWiz listing provides a separate copy of the development tools. StoreWiz manages its own launcher automatically. The CoreWiz package opens an offline source viewer.

{{packages}}

The files are not signed by Microsoft or Apple, so your system can warn about one that you downloaded with a browser. On Linux you also need OpenGL and `curl`.

## Quick start {#quick-start}

1. Open StoreWiz. **Discover** lists the apps that run on your computer.
2. Pick an app, or type a few letters to search.
3. Choose **Install**. Check the publisher and the address in the window that opens, then agree.
4. Choose **Open** when it is done. The app is also in your menu.

## Recipes {#recipes}

### Update your apps {#update-apps}

Open **Updates** to see the apps that have a newer version, with a button for one app or for all of them.

ExeWiz does not replace an installed unsigned app with another file. For those apps StoreWiz shows the publisher and the address, asks you, removes the old version and installs the new one. If the new version fails, StoreWiz puts the old one back. If that fails too, it keeps the file of the old version and says where it is.

### Remove an app {#remove-app}

Open **Installed**, find the app and remove it. This list also shows apps that you installed from a `.ewz` file without StoreWiz.

### Add another library {#add-library}

A library is one `index.json` file on a web server. Open **Libraries**, paste its https address and choose **Add**. When two libraries list the same app, the higher one in the list counts, so you decide which one goes first.

The keeper of a library chooses what you are offered. Add only libraries that you trust.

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

[StoreWiz source and release notes](https://github.com/BatchRouter/StoreWiz/releases/tag/v0.1.1)

## Troubleshooting {#troubleshooting}

- **The list says that it is old.** StoreWiz could not reach the library and shows the last list it saved. Check your connection and press **F5**. Installed apps open as usual.
- **An app is missing from the list.** It may not have a package for your system or processor. The [library page](https://batchrouter.github.io/StoreWiz/) shows the systems of every app.
- **The window stays open when you close it.** An app is being installed or removed. The window closes when that step has ended.
- **Which version do I have?** Run `storewiz --version` on Linux. On Windows look under Installed apps, and on macOS choose **Get Info** on StoreWiz in Finder.
