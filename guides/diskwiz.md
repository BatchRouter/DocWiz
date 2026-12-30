## Install {#install}

{{online-installer}}

{{packages}}

## Quick start {#quick-start}

Open **DiskWiz** with `dwz desktop`, or run `dwz` in an interactive terminal for the terminal editor. Choose a drive to see its partitions and unallocated ranges. Inspect a region to read its start offset and size. Physical drives are read-only. You can queue changes to their geometry and export a plan for review.

For a plain inventory listing or JSON suitable for a script, run these commands.

```sh
dwz list
dwz list --json
```

On Linux, DiskWiz reads `lsblk` inventory. On Windows it uses Storage PowerShell cmdlets. On macOS, it reads `diskutil` property-list output.

## Recipes {#recipes}

### Choose terminal, desktop or scripted output {#launch-modes}

| Command | Opens |
| --- | --- |
| `dwz` | Terminal editor with interactive input and output, help when redirected. |
| `dwz tui` | Terminal editor explicitly. |
| `dwz desktop` | Desktop editor in a graphical session. |
| `diskwiz` | Desktop editor for existing shortcuts and installations. |
| `dwz list --json` | Read-only inventory on standard output. |

Use the terminal and desktop editors to inspect region sizes and start offsets. Stage changes against the proposed geometry and review the plan before exporting it. Physical-disk operations stop at planning and export. To practice writing, create a fresh image file using the disposable-image example below.

### Stage a terminal image draft {#terminal-draft}

Open `dwz tui` and press **n** to add a draft. Enter a capacity such as `32 MiB` and confirm. Use **2** to view **Regions**, select a free range with the arrow keys, then press **c**. Enter a partition name such as `Data` and a size such as `8 MiB`. Use Tab to move between fields and Enter to stage the operation.

Press **4** to review **Queue**. Press **u** to undo the last change or **e** to export the projected layout and operation list to a new JSON file. When the draft matches the intended geometry, press **w**, give it a fresh `.img` filename and confirm. Use **?** for shortcuts and **q** to quit. Use **s** for settings or **f** to refresh the physical inventory.

### Inspect an existing image without mounting it {#inspect-image}

In the desktop editor, choose **Open image** or press **Ctrl+O** (**Command+O** on macOS). In the terminal editor, press **o**. You can also read a local file from a script. Try the [sample image](#gpt-image) after creating it.

```sh
dwz inspect demo.img --json
```

DiskWiz reads partition metadata from raw IMG files and fixed or dynamic VHDX images. It leaves the source file untouched. A readable partition table tells you where the partitions begin and end. To verify the contents, check the filesystem separately.

### Compare and recover a layout {#review-plan}

Compare the original and proposed partitions on the same scale. Choose **Expand map** to select a tiny region. Read the exact size in the details panel because the expanded widths are illustrative.

After a restart, **Restore** opens a saved draft for review. For a physical plan, check the device yourself. Two devices can report the same model and geometry. If the inventory has changed, refresh it and inspect the drive again.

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
dwz plan --image-size 33554432 --operations operations.json
dwz create-image --output demo.img --image-size 33554432 --operations operations.json
```

The result is a raw GPT image with partition entries. It contains no filesystem. In the GUI, **New disk image** starts an image draft so you can stage partitions before choosing **Write new image**.

### Export a physical plan without changing the disk {#physical-plan}

Obtain a disk ID with `dwz list --json`. Review that disk and any affected partitions before staging operations. Substitute the exact ID returned on your machine for `DISK_ID`. Use an unused output filename.

```sh
dwz plan --disk "DISK_ID" --operations operations.json --output reviewed-plan.json
```

Choose a start offset and size aligned to the disk's reported logical sector size, within the usable disk range and outside existing partitions. A plan describes geometry. Copying, formatting, and filesystem changes take separate tools.

## Reference {#reference}

| Command or operation | Purpose |
| --- | --- |
| `dwz list [--json]` | Read physical disk and partition inventory. |
| `dwz inspect IMAGE [--json]` | Read partition metadata from an existing IMG or VHDX file. |
| `dwz plan --disk ID --operations FILE [--output FILE]` | Validate a plan against a physical disk's current layout. |
| `dwz plan --image-size BYTES --operations FILE [--output FILE]` | Validate proposed operations for a new GPT image. |
| `dwz create-image --output FILE.img --image-size BYTES --operations FILE` | Write a new GPT image with the planned geometry. |
| `create` | Set `start_bytes`, `size_bytes` and `name`. |
| `delete` | Provide the `partition_id` to remove from the plan. |
| `resize` | Provide `partition_id` and the new `size_bytes`. |

Run `dwz --help` or `dwz plan --help` for details. Keep plan and output filenames separate. [Source and verification](https://github.com/BatchRouter/DiskWiz)

### Plan geometry from an agent {#mcp}

With [McpWiz](../mcpwiz/#mcp) and the DiskWiz CLI, use `diskwiz_plan` to preview a hypothetical GPT image. For the 32 MiB example above, send `{"image_size_bytes":33554432,"operations":[{"kind":"create","start_bytes":1048576,"size_bytes":8388608,"name":"Data"}]}`. The call neither writes an image nor touches a physical disk.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.4.1** · **Open BootWiz is unavailable in sample mode.** Refreshing **Sample layout** keeps the example in memory. Close the sample, clear `DISKWIZ_SAMPLE` and start a normal DiskWiz session to open the separate USB writer. Check the target drive carefully before writing.

- **DiskWiz cannot inspect an image.** Check the image format. Extended MBR partitions, differencing VHDX files and VHDX logs that need replay fall outside the supported layouts.
- **A drive is missing or has incomplete geometry.** Refresh the inventory, verify that the operating system reports the drive and partitions, and review inventory warnings. Use a new image draft for a self-contained practice case.
- **A proposed range fails validation.** Check logical sector alignment, reserved table regions, disk bounds and existing partitions.
- **The output exists.** Pick a new filename. DiskWiz writes images and exports to new paths.
- **The desktop fails to open on Linux.** Verify that an X11 or Wayland desktop session and working OpenGL are available. The `list` and `plan` commands work from a terminal.
