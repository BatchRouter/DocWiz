# DocWiz

DocWiz is the searchable guide to the Wiz file tools from [BatchRouter](https://batchrouter.com). Find platform downloads, verification commands, task recipes, CLI arguments and local MCP setup in one place.

[Read the guides](https://batchrouter.github.io/DocWiz/) · [Get the released tools](https://batchrouter.github.io/StartWiz/) · [Development workspace](https://batchrouter.github.io/CoreWiz/)

## Install

Open [DocWiz](https://batchrouter.github.io/DocWiz/) in a browser on Windows, macOS or Linux. For a local copy, clone the source with Git and serve the checked-in HTML with Python 3.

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

## Quick start

Select a tool or press `/` to search. Try `verify archive` or `SHA-256`. Use the arrow keys to select a result, Enter to open it and Escape to close the search. Use **Copy** beside a command block to copy it.

The **Install** section shows supported platforms and package checksums for released tools. Development sections use local source builds. GrepWiz, HashWiz, WatchWiz and BenchWiz currently build from development checkouts.

## Features

| Guide | What it covers |
| --- | --- |
| [SpaceWiz](https://batchrouter.github.io/DocWiz/spacewiz/) | Inspect disk usage, review caches and scan from a terminal. |
| [SearchWiz](https://batchrouter.github.io/DocWiz/searchwiz/) | Index folder and file names and find matching paths. |
| [CopyWiz](https://batchrouter.github.io/DocWiz/copywiz/) | Copy files with optional byte verification and preview additive sync in development. |
| [ZipWiz](https://batchrouter.github.io/DocWiz/zipwiz/) | Create, list, test and extract archives. |
| [GrepWiz](https://batchrouter.github.io/DocWiz/grepwiz/) | Search contents with regex, context and replacement previews. |
| [HashWiz](https://batchrouter.github.io/DocWiz/hashwiz/) | Verify files against checksums and identify byte-identical files. |
| [WatchWiz](https://batchrouter.github.io/DocWiz/watchwiz/) | Stream and filter filesystem events. |
| [BenchWiz](https://batchrouter.github.io/DocWiz/benchwiz/) | Time commands and sequential I/O, and compare reproducible samples. |
| [McpWiz](https://batchrouter.github.io/DocWiz/mcpwiz/) | Connect a local MCP client to the Wiz tools. |
| [StartWiz](https://batchrouter.github.io/DocWiz/startwiz/) | Choose the correct download and compare its checksum. |
| [CoreWiz](https://batchrouter.github.io/DocWiz/corewiz/) | Build the workspace and reuse shared Rust crates. |

## Research and benchmarks

DocWiz’s product guides link to original research and measurement details. Compare [SearchWiz's indexing methodology](https://github.com/BatchRouter/SearchWiz/blob/main/docs/performance.md), [CopyWiz's file transfer study](https://batchrouter.github.io/CopyWiz/research.html) and the [ZipWiz compression experiments](https://batchrouter.github.io/ZipWiz/research/) in their original hardware and workload contexts.

## Build from source

Use Rust and Cargo 1.85+ with your platform's native linker. Edit the Markdown files in [guides/](guides/) and rebuild the HTML, sitemap and search index.

```sh
cargo run --locked
cargo run --locked -- --check
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

Keep the explicit `{#anchor}` on each heading to preserve inbound links. Release tables and status labels live in [the Rust catalog](src/). Commit the resulting `site/` output alongside any source change. GitHub Pages serves `site/` with relative links under `/DocWiz/`. Select **GitHub Actions** as the Pages source, then promote the reviewed changes to `main` to trigger deployment.

## The Wiz family

[StartWiz](https://batchrouter.github.io/StartWiz/) publishes installers, [CoreWiz](https://batchrouter.github.io/CoreWiz/) provides the developer workspace, and [DocWiz](https://batchrouter.github.io/DocWiz/) documents the tools. All are made by [BatchRouter](https://batchrouter.com).

## License

[Apache License 2.0](LICENSE). The bundled Inter web font is under the [SIL Open Font License 1.1](site/assets/Inter-LICENSE.txt).
