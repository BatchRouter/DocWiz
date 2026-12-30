## Install {#install}

{{online-installer}}

{{packages}}

## Quick start {#quick-start}

In the directory containing a downloaded file, compute its SHA-256 and compare it with the value from the publisher. Use the actual filename instead of `download.zip`.

```sh
hwz --algorithm sha256 hash ./download.zip
```

BLAKE3 is the default for new local inventories. Choose SHA-256 when comparing checksums from a publisher.

## Recipes {#recipes}

### Compare a copied file in the desktop app {#desktop}

Open `hwz desktop`, choose **Hash**, and use **Add files** to select the original and its copy. Choose the algorithm and select **Calculate**. Identical digest strings are the expected result for an unchanged copy. Use the manifest check workflow when you need to repeat verification after moving a tree, or the duplicates workflow to group matching files by content.

The long command `hashwiz` remains available. Use `hwz --help` to see the available commands. For routine scripting, specify `hash`, `create`, `check` or `duplicates` explicitly.

### Create and verify a one-file fixture {#sample-manifest}

In an empty PowerShell working directory, run the following. Keeping the manifest next to the file lets the check use its default root.

```powershell
Set-Content -Encoding ascii ./note.txt 'Wiz verification example'
hwz --algorithm sha256 create ./note.txt -o ./checksums.json
hwz check ./checksums.json
```

On macOS or Linux, create the input with `printf '%s\n' 'Wiz verification example' > note.txt`. The first check reports `ok` for the file. Change `note.txt` and rerun the check to see a reported mismatch and status 1. The check reads the digest algorithm saved in the manifest.

### Make a portable backup manifest {#backup-manifest}

Start with an existing `Photos` directory and a fresh manifest path. Paths in the JSON file are relative to the scanned tree. When the manifest is stored outside that tree, supply `--root` for verification.

```sh
hwz create ./Photos -o ./photos.checksums.json
hwz check ./photos.checksums.json --root ./Photos
```

To keep a manifest alongside the files, create `./Photos/checksums.json` inside the tree and run `hwz check ./Photos/checksums.json`. The default verification root is the manifest's parent directory.

### Review identical files {#duplicate-files}

```sh
hwz --json duplicates ./Photos ./Exports
```

Duplicate detection groups by file size and digest, then compares candidate files byte for byte. Hard links to the same physical file do not add savings. JSON estimates logical duplicate bytes. Free space gained by later cleanup depends on the filesystem and links. Review the report before taking action. `duplicates` only reads files.

## Reference {#reference}

| Command or option | Effect |
| --- | --- |
| `hash PATH...` | Hash the supplied paths. |
| `create PATH -o MANIFEST` | Write a new manifest using exclusive creation. |
| `check MANIFEST [--root DIRECTORY]` | Verify files against the hashes and paths in a manifest. |
| `duplicates PATH...` | Find byte-identical physical files in one or more trees. |
| `--algorithm blake3\|sha256`, `--jobs N`, `--json` | Set digest, concurrency or JSON output. Options work before or after the command. |

Exit status 0 includes an empty duplicate report. Status 1 indicates an operation failure or failed verification, and status 2 indicates incorrect usage. Tree scans skip symlinks and special files. [Source and CLI reference](https://github.com/BatchRouter/HashWiz)

### Hashing benchmarks {#benchmark}

Across nine warm Windows 11 runs on a Ryzen 5 3600 with an NVMe drive, hashing a 256 MiB file with SHA-256 took a median 317.3 ms in HashWiz and 429.5 ms in CertUtil. Across a 24-file, 384 MiB BLAKE3 fixture, the median fell from 333.6 to 94.1 ms when increasing from one worker to eight. [Measured runs](https://github.com/BatchRouter/HashWiz/blob/dev/benchmarks/windows-ryzen3600.csv)

## MCP {#mcp}

[McpWiz](../mcpwiz/#mcp) can expose `hashwiz_hash` when it finds HashWiz. For example, call it with `{"paths":["Exports/report.zip"],"algorithm":"sha256"}` to get the digest for an existing file in the workspace.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.3.4** · **Two manifest entries resolve to one file.** Check whether the destination treats upper- and lowercase names as identical. Verify both entries on a filesystem that preserves them as distinct files.

- **The check cannot find files after a move.** Use `--root` to point at the directory whose immediate entries match the paths in the manifest.
- **The manifest already exists.** Keep it as a previous record and choose a new output filename.
- **A checksum mismatch appears.** Inspect the reported path and compare it with the expected version. Verify a stable snapshot when the source is being edited.
