<p align="center"><img src=".github/wiz-mark.svg" width="96" height="96" alt=""></p>
<h1 align="center">DocWiz</h1>
<p align="center">Find the right Wiz command for the job, from installing a tool to verifying a backup.</p>

## Install

**[Open the docs](https://batchrouter.github.io/DocWiz/)** or serve a local copy with Git and Python 3.

**Windows PowerShell**

```powershell
git clone https://github.com/BatchRouter/DocWiz.git
cd DocWiz
py -3 -m http.server 8000 --bind 127.0.0.1 --directory site
```

**macOS and Linux**

```sh
git clone https://github.com/BatchRouter/DocWiz.git
cd DocWiz
python3 -m http.server 8000 --bind 127.0.0.1 --directory site
```

Open `http://127.0.0.1:8000/`. You can also open `site/index.html` directly. If the browser restricts clipboard access, the Copy button selects the command for manual copying.

For offline reading, open the [latest DocWiz release](https://github.com/BatchRouter/DocWiz/releases/latest) and download `SHA256SUMS` with the file you choose. If the release includes `DocWiz-Setup.ewz`, verify it and open it with [ExeWiz](https://batchrouter.github.io/DocWiz/exewiz/#install). The viewer uses your browser. You can also verify and extract the site ZIP, then open `site/index.html`.

Check the downloaded file against its entry in `SHA256SUMS`. These examples use the ZIP from [v0.2.8](https://github.com/BatchRouter/DocWiz/releases/tag/v0.2.8). Substitute the filename from your release.

| Platform | Check the download |
| --- | --- |
| Windows PowerShell | `Get-FileHash -Algorithm SHA256 .\docwiz-v0.2.8.zip` |
| macOS | `shasum -a 256 ./docwiz-v0.2.8.zip` |
| Linux | `sha256sum ./docwiz-v0.2.8.zip` |

[Website](https://batchrouter.github.io/DocWiz/) · [Downloads](https://github.com/BatchRouter/DocWiz/releases) · [Docs](https://batchrouter.github.io/DocWiz/) · [Contribute](CONTRIBUTING.md)

## Quick start

Choose from the [Wiz tools directory](https://batchrouter.github.io/DocWiz/#tools), browse [common tasks](https://batchrouter.github.io/DocWiz/#tasks), or press `/` to search. Try `verify archive` or `SHA-256`. Use the arrow keys to select a result, Enter to open it and Escape to close the search. Use **Copy** beside a command block to copy it.

In a guide, the header’s **Install** link opens that tool’s local installation section. From the directory, **Install** opens StoreWiz setup. Use [Compare file tools](https://batchrouter.github.io/DocWiz/startwiz/#choose-a-tool) to choose between filename and text search, storage scans and duplicate checks, or copying and archive recovery. For a single app, compare its setup package against the linked SHA-256 manifest and open it in [ExeWiz](https://batchrouter.github.io/DocWiz/exewiz/#install). ShellWiz’s package opens the Windows 11 x64 preview. Use [StartWiz](https://batchrouter.github.io/StartWiz/) to compare platform options or [StoreWiz](https://batchrouter.github.io/DocWiz/storewiz/#quick-start) to review and install several apps together.

## Features

| Guide | What it covers |
| --- | --- |
| [SpaceWiz](https://batchrouter.github.io/DocWiz/spacewiz/) | Inspect disk usage, review caches and scan from a terminal. |
| [SearchWiz](https://batchrouter.github.io/DocWiz/searchwiz/) | Index folder and file names and find matching paths. |
| [CopyWiz](https://batchrouter.github.io/DocWiz/copywiz/) | Copy files with optional byte verification or open the desktop transfer window. |
| [ZipWiz](https://batchrouter.github.io/DocWiz/zipwiz/) | Create, list, test and extract archives. |
| [GrepWiz](https://batchrouter.github.io/DocWiz/grepwiz/) | Search contents with regex, context and replacement previews. |
| [HashWiz](https://batchrouter.github.io/DocWiz/hashwiz/) | Verify files against checksums and identify byte-identical files. |
| [WatchWiz](https://batchrouter.github.io/DocWiz/watchwiz/) | Stream and filter filesystem events. |
| [BenchWiz](https://batchrouter.github.io/DocWiz/benchwiz/) | Benchmark the whole PC, or time commands and sequential I/O. |
| [TaskWiz](https://batchrouter.github.io/DocWiz/taskwiz/) | Monitor processes, CPU, memory and I/O from a desktop window or terminal. |
| [DiskWiz](https://batchrouter.github.io/DocWiz/diskwiz/) | Inspect disks, check partition geometry and create a fresh GPT image. |
| [ApiWiz](https://batchrouter.github.io/DocWiz/apiwiz/) | Send HTTP requests, replay a collection and inspect responses. |
| [McpWiz](https://batchrouter.github.io/DocWiz/mcpwiz/) | Connect a local MCP client to the Wiz tools. |
| [ShellWiz](https://batchrouter.github.io/DocWiz/shellwiz/) | Try a custom taskbar and desktop on Windows or Linux. |
| [FileWiz](https://batchrouter.github.io/DocWiz/filewiz/) | Browse folders and preview files on Windows and Linux. |
| [KeyWiz](https://batchrouter.github.io/DocWiz/keywiz/) | Edit ShellWiz shortcuts on Windows and Linux. |
| [DesignWiz](https://batchrouter.github.io/DocWiz/designwiz/) | Browse Wiz Sunset icons and reuse the published web styles. |
| [StoreWiz](https://batchrouter.github.io/DocWiz/storewiz/) | Install several tools in one go from a window or terminal. |
| [SortWiz](https://batchrouter.github.io/DocWiz/sortwiz/) | Sort a folder full of files by what is in them. |
| [TermWiz](https://batchrouter.github.io/DocWiz/termwiz/) | Run shells in tabs and split panes. |
| [MailWiz](https://batchrouter.github.io/DocWiz/mailwiz/) | Try an offline inbox, set up accounts and review calendar imports. |
| [LoginWiz](https://batchrouter.github.io/DocWiz/loginwiz/) | Review recovery steps before testing sign-in on a disposable VM. |
| [BuildWiz](https://batchrouter.github.io/DocWiz/buildwiz/) | Check a workflow pin and audit platform packages. |
| [NoteWiz](https://batchrouter.github.io/DocWiz/notewiz/) | Link Markdown notes, restore a copy and sync a vault. |
| [ContextWiz](https://batchrouter.github.io/DocWiz/contextwiz/) | Preview a right-click menu and save a profile for compatible apps. |
| [BootWiz](https://batchrouter.github.io/DocWiz/bootwiz/) | Write Linux, Windows and Raspberry Pi images to USB sticks. |
| [ExeWiz](https://batchrouter.github.io/DocWiz/exewiz/) | Download a native launcher kit to open online installers and portable app packages. |
| [StartWiz](https://batchrouter.github.io/DocWiz/startwiz/) | Choose a download, check its checksum and [follow releases in an Atom reader](https://batchrouter.github.io/DocWiz/startwiz/#release-feed). |
| [CoreWiz](https://batchrouter.github.io/DocWiz/corewiz/) | Build the workspace and reuse shared Rust crates. |
| [DocWiz](https://batchrouter.github.io/DocWiz/docwiz/) | Search the manuals or open the offline guide archive. |

## Research and benchmarks

DocWiz’s product guides link to original research and measurement details. Compare [SearchWiz's indexing methodology](https://github.com/BatchRouter/SearchWiz/blob/main/docs/performance.md), [CopyWiz's file transfer study](https://batchrouter.github.io/CopyWiz/research.html) and the [ZipWiz compression experiments](https://batchrouter.github.io/ZipWiz/research/) in their original hardware and workload contexts.

## Build from source

Use Rust and Cargo 1.85+ with your platform's native linker. Edit the Markdown files in [guides/](guides/) and rebuild the HTML, sitemap and search index.

```sh
cargo run --locked
cargo run --locked -- --check
cargo test --locked --all-targets
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

The footer lists the Wiz projects from `templates/projects.json`, and `site/assets/wiz-shell.css` holds the shared header, footer and sizes. Both are copies from [DesignWiz](https://github.com/BatchRouter/DesignWiz/tree/main/website). When a new manual goes live, check that the product’s Docs link opens the guide. TermWiz, NoteWiz and ContextWiz use their DocWiz pages through the shared navigation. Keep the [project list](templates/projects.json) in sync with DesignWiz when a manual replaces a temporary documentation link.

Guide pages publish the visible **All tools** breadcrumb and a canonical link to the public manual, including in the offline copy. The missing-page template stays out of the index and omits structured data. Check those cases with the Rust tests after changing page templates.

Keep the explicit `{#anchor}` on each heading to preserve inbound links. Release tables and status labels live in [the Rust catalog](src/). Commit the resulting `site/` output alongside any source change. Select **GitHub Actions** as the Pages source. The workflow serves `site/` with relative links under `/DocWiz/`.

The same workflow packages `docwiz-v<version>.zip`, the offline viewer `DocWiz-Setup.ewz` and `SHA256SUMS` for publication when a tag matching the Cargo version points to a verified commit on `main`. After the linked release assets are public, run the workflow on `main` to deploy the site.

## The Wiz family

[StartWiz](https://batchrouter.github.io/StartWiz/) lists downloads, [StoreWiz](https://batchrouter.github.io/StoreWiz/) installs apps, [CoreWiz](https://batchrouter.github.io/CoreWiz/) provides the developer workspace, and [DocWiz](https://batchrouter.github.io/DocWiz/) documents the tools. All are made by [BatchRouter](https://batchrouter.com).

Read the [Wiz website privacy and analytics notice](https://batchrouter.github.io/DocWiz/privacy/).

## License

[Apache License 2.0](LICENSE). The bundled Inter web font is under the [SIL Open Font License 1.1](site/assets/Inter-LICENSE.txt).
