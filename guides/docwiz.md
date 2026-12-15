## Install {#install}

[Open the guide directory](../) or keep a verified copy for offline use. Download the [v0.1.2 site ZIP](https://github.com/BatchRouter/DocWiz/releases/download/v0.1.2/docwiz-v0.1.2.zip) and its [SHA-256 manifest](https://github.com/BatchRouter/DocWiz/releases/download/v0.1.2/SHA256SUMS). Compare the ZIP checksum and extract the archive. Open `site/index.html` in your browser.

| System | Check the ZIP from the download folder |
| --- | --- |
| Windows PowerShell | `Get-FileHash -Algorithm SHA256 .\docwiz-v0.1.2.zip` |
| macOS | `shasum -a 256 ./docwiz-v0.1.2.zip` |
| Linux | `sha256sum ./docwiz-v0.1.2.zip` |

## Quick start {#quick-start}

Press **/** to open search or choose **Search docs**. Try `verify download`, `preview files` or `McpWiz`. Use the arrow keys to select a result, Enter to open it and Escape to close search. The same index works in the offline archive.

## Recipes {#recipes}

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

## Reference {#reference}

- [Guide directory](../) · [Contributor instructions](https://github.com/BatchRouter/DocWiz/blob/dev/CONTRIBUTING.md) · [Release history](https://github.com/BatchRouter/DocWiz/releases)
- [Choose and install tools with StartWiz](../startwiz/#install)
- [Website privacy and analytics notice](../privacy/). The offline archive runs without analytics.

## Troubleshooting {#troubleshooting}

- **Search is unavailable.** Extract the whole ZIP and open the extracted `site/index.html`. The search index lives in `site/assets/`.
- **Copy is blocked by the browser.** Select the command manually or serve the files from the checkout with `python -m http.server 8000 --bind 127.0.0.1 --directory site`, then open `http://127.0.0.1:8000/`.
- **A link requires the internet.** The offline ZIP contains the guides. Package downloads, source repositories and external references are online.
