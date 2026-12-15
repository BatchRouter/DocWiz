## Install {#install}

{{online-installer}}

{{packages}}

## Quick start {#quick-start}

Open **DiskWiz** or run `diskwiz` with no arguments. Choose a drive to see its partitions and unallocated ranges. Inspect a region to read its start offset and size. Physical drives are read-only. You can queue changes to their geometry and export a plan for review.

To inspect the same inventory from a terminal, run:

```sh
diskwiz list
diskwiz list --json
```

On Linux, DiskWiz reads `lsblk` inventory. On Windows it uses Storage PowerShell cmdlets. On macOS, it reads `diskutil` property-list output.

## Recipes {#recipes}

### Change map labels or the starting image size {#settings-search}

In the desktop app, open **Settings** or press Ctrl+, (Cmd+, on macOS). Press Ctrl+F (Cmd+F on macOS) and search for `labels` or `capacity`. Use **Partition map** to show or hide labels on regions large enough to fit them. Use **Disk images** to set the initial capacity of new drafts during the current session.

### Plan and create a disposable GPT image {#gpt-image}

In an empty working directory, save this array as `operations.json`. It describes one 8 MiB data partition starting 1 MiB from the start of the image.

```json
[
  {
    "kind": "create",
    "start_bytes": 1048576,
    "size_bytes": 8388608,
    "name": "Data"
  }
]
```

Plan a 32 MiB image, then create it at a fresh filename. `--image-size` and the operation fields use bytes.

```sh
diskwiz plan --image-size 33554432 --operations operations.json
diskwiz create-image --output demo.img --image-size 33554432 --operations operations.json
```

The result is a raw GPT image with partition entries. It contains no filesystem. In the GUI, **New disk image** starts an image draft so you can stage partitions before choosing **Write new image**.

### Export a physical plan without changing the disk {#physical-plan}

Obtain a disk ID with `diskwiz list --json`. Review that disk and any affected partitions before staging operations. Substitute the exact ID returned on your machine for `DISK_ID`. Use an unused output filename.

```sh
diskwiz plan --disk "DISK_ID" --operations operations.json --output reviewed-plan.json
```

Choose a start offset and size aligned to the disk's reported logical sector size, within the usable disk range and outside existing partitions. A plan describes geometry. Copying, formatting, and filesystem changes take separate tools.

## Reference {#reference}

| Command or operation | Purpose |
| --- | --- |
| `diskwiz list [--json]` | Read physical disk and partition inventory. |
| `diskwiz plan --disk ID --operations FILE [--output FILE]` | Validate a plan against a physical disk's current layout. |
| `diskwiz plan --image-size BYTES --operations FILE [--output FILE]` | Validate proposed operations for a new GPT image. |
| `diskwiz create-image --output FILE.img --image-size BYTES --operations FILE` | Write a new GPT image with the planned geometry. |
| `create` | Set `start_bytes`, `size_bytes` and `name`. |
| `delete` | Provide the `partition_id` to remove from the plan. |
| `resize` | Provide `partition_id` and the new `size_bytes`. |

Run `diskwiz --help` or `diskwiz plan --help` for details. Keep plan and output filenames separate. [Source and verification](https://github.com/BatchRouter/DiskWiz)

### Plan geometry from an agent {#mcp}

With [McpWiz](../mcpwiz/#mcp) and the DiskWiz CLI, use `diskwiz_plan` to preview a hypothetical GPT image. For the 32 MiB example above, send `{"image_size_bytes":33554432,"operations":[{"kind":"create","start_bytes":1048576,"size_bytes":8388608,"name":"Data"}]}`. The call neither writes an image nor touches a physical disk.

## Troubleshooting {#troubleshooting}

- **A drive is missing or has incomplete geometry.** Refresh the inventory, verify that the operating system reports the drive and partitions, and review inventory warnings. Use a new image draft for a self-contained practice case.
- **A proposed range fails validation.** Check logical sector alignment, reserved table regions, disk bounds and existing partitions.
- **The output exists.** Pick a new filename. DiskWiz writes images and exports to new paths.
- **The desktop fails to open on Linux.** Verify that an X11 or Wayland desktop session and working OpenGL are available. The `list` and `plan` commands work from a terminal.
