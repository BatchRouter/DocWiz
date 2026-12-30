## Install {#install}

For offline reading, open the [latest DocWiz release](https://github.com/BatchRouter/DocWiz/releases/latest) and download `SHA256SUMS` with the file you choose. If the release includes `DocWiz-Setup.ewz`, verify it and open it with [ExeWiz](https://batchrouter.github.io/DocWiz/exewiz/#install). The viewer uses your browser. You can also verify and extract the site ZIP, then open `site/index.html`.

Check the downloaded file against its entry in `SHA256SUMS`. These examples use the ZIP from [v0.2.7](https://github.com/BatchRouter/DocWiz/releases/tag/v0.2.7). Substitute the filename from your release.

| Platform | Check the download |
| --- | --- |
| Windows PowerShell | `Get-FileHash -Algorithm SHA256 .\docwiz-v0.2.7.zip` |
| macOS | `shasum -a 256 ./docwiz-v0.2.7.zip` |
| Linux | `sha256sum ./docwiz-v0.2.7.zip` |

[Offline ZIP](https://github.com/BatchRouter/DocWiz/releases/download/v0.2.7/docwiz-v0.2.7.zip) · [Offline viewer for ExeWiz](https://github.com/BatchRouter/DocWiz/releases/download/v0.2.7/DocWiz-Setup.ewz) · [SHA-256 manifest](https://github.com/BatchRouter/DocWiz/releases/download/v0.2.7/SHA256SUMS)

## Quick start {#quick-start}

Press **/** to open search or choose **Search guides** in the directory or **Search** in a guide. Try `verify download`, `preview files` or `McpWiz`. Use the arrow keys to select a result, Enter to open it and Escape to close search. The same index works in the offline archive. In a product guide, choose **Install** in the header to jump to that tool’s installation instructions. Use **All tools** to compare guides.

## Recipes {#recipes}

### Browse all tools offline {#offline-navigation}

Extract the whole ZIP and start with `site/index.html`. The **Wiz tools** grid is the first section. Open **DiskWiz** and choose **Recipes** under **On this page**. Use **All tools** to return to the directory. To jump straight to a recipe, search for `GPT image`, press ↓ to focus the first match and press Enter. Press Esc to close search and return focus to the control that opened it.

Copy a command using **Copy** beside the block. When browser permissions prevent direct copying, DocWiz selects the command for you to copy manually. Package downloads need an internet connection. If you're setting up an offline computer, transfer the launcher kit, applicable offline app package and checksum manifest together.

### Find a command you can run now {#find-command}

Start from a task, such as [check a copy against a checksum](../hashwiz/#quick-start). Check **Install** for platform support, follow **Quick start** for an example and use **Copy** beside a command block. Replace example paths with your own paths before running a command.

### Update a guide locally {#update-guide}

Clone the public repository. Use Rust and Cargo 1.85 or newer. Edit a Markdown file under `guides/`, preserving the existing heading IDs.

```sh
git clone https://github.com/BatchRouter/DocWiz.git
cd DocWiz
cargo run --locked
cargo run --locked -- --check
```

Open `site/index.html`, exercise the updated example, and check its search results. The source and generated site belong in the same contribution.

### Check an app version offline {#check-version}

Enter `Undo send` in the search bar and open the MailWiz result. The preview label and tag at the top tell you which build the guide describes. Follow **Install** to compare downloads for that version. Use [the live Wiz report](../startwiz/#release-status) to check a more recent publication. A saved ZIP retains the guides, search index and examples from its own tag.

## Reference {#reference}

- [Guide directory](../) · [Contributor instructions](https://github.com/BatchRouter/DocWiz/blob/dev/CONTRIBUTING.md) · [Release history](https://github.com/BatchRouter/DocWiz/releases)
- [Compare downloads with StartWiz](../startwiz/#quick-start) · [Install apps with StoreWiz](../storewiz/#install)
- [Website privacy and analytics notice](../privacy/). The offline archive runs without analytics.

## Troubleshooting {#troubleshooting}

- **Search is unavailable.** Extract the whole ZIP and open the extracted `site/index.html`. The search index lives in `site/assets/`.
- **Copy is blocked by the browser.** Select the command manually or serve the files from the checkout with `python -m http.server 8000 --bind 127.0.0.1 --directory site`, then open `http://127.0.0.1:8000/`.
- **A link requires the internet.** The offline ZIP contains the guides. Package downloads, source repositories and external references are online.
