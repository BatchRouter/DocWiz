## Install {#install}

{{online-installer}}

{{packages}}

## Quick start {#quick-start}

From a directory containing `src`, watch it in one terminal. Edit or create a file under `src` from a second terminal or your editor. The first terminal prints up to three events and exits after 15 seconds if it has received fewer.

```sh
wwz --max-events 3 --timeout-ms 15000 ./src
```

Without an event limit or timeout, press Ctrl+C when finished.

## Recipes {#recipes}

### Observe a save in the desktop app {#desktop}

Run `wwz desktop`, add a scratch folder under **Watch paths** and start watching. Save a file there from another window and inspect the event kind and path. A single save can produce several events when the editor replaces the file through a temporary path. The current view keeps up to 4,096 recent records. Use **Pause view** to hold the display while the watch continues. Filter the view by path or event kind and use **Export view** to save those visible records as JSON Lines. Choose Stop when you have the events you need.

An interactive `wwz` with no arguments also opens the desktop app. For scripts and pipelines, supply the watch path and options explicitly. The long name `watchwiz` remains available for command-line watching. Use `wwz -- desktop` to watch a folder literally named `desktop`.

### Capture one matching file creation {#capture-one}

Create an empty folder called `watch-demo` and run this from its parent. Wait for the ready message.

```sh
wwz --kind create --include '*.txt' --max-events 1 --timeout-ms 30000 --json ./watch-demo
```

In a second terminal, save a new `hello.txt` at the top level of `watch-demo`. The first terminal writes one create event and exits. Use the same example without `--kind create` to see the other events your editor emits.

### Keep only relevant project changes {#filter-events}

Globs are root-relative and use forward slashes on every OS. Quote them to keep the shell from expanding them first.

```sh
wwz --json --include '**/*.rs' --exclude 'target/**' \
  --kind create --kind modify --debounce-ms 150 .
```

This POSIX shell example uses a backslash for continuation. In PowerShell, paste the command on one line without the backslash. Each stdout line contains a JSON event with `kind`, `paths` and `observed_at_ms`. A rename endpoint may include `rename_side`. Status and errors go to stderr.

### Watch a network mount or WSL path {#polling}

When native notifications are silent or inconsistent on a mounted filesystem, poll at a suitable interval. This command checks a mounted directory every 500 ms for up to 30 seconds.

```sh
wwz --poll --poll-interval-ms 500 --timeout-ms 30000 /mnt/share
```

Polling observes create, modify and remove. A move can appear as a remove and a create. Short-lived changes between snapshots can be missed.

## Reference {#reference}

| Option | Effect |
| --- | --- |
| `--include GLOB` / `--exclude GLOB` | Filter root-relative paths, repeatable. |
| `--kind KIND` | Filter to create, modify, remove, rename or other, repeatable. |
| `--no-recursive` | Watch without recursing into subdirectories. |
| `--debounce-ms MS` | Suppress repeat events with the same kind and paths, 100 ms by default. |
| `--max-events COUNT` / `--timeout-ms MS` | Stop at the event count or after the time limit. A timeout without events succeeds. |
| `--poll` / `--poll-interval-ms MS` | Force polling or set its interval, 250 ms by default. |

Native notifications are preferred, with startup fallback if native watching cannot be set up. Native backends can deliver rename endpoints separately. Paths are absolute and can carry the Windows verbatim prefix. [Source and command reference](https://github.com/BatchRouter/WatchWiz)

### Event latency benchmark {#benchmark}

For 30 measured file creations on Windows 11 and NTFS with a Ryzen 5 3600, the median create-to-JSON latency was 1.52 ms using native notifications and 107.67 ms with 250 ms polling. The p95s were 53.28 ms and 262.73 ms. [Raw measurements](https://github.com/BatchRouter/WatchWiz/blob/dev/bench/windows-ntfs.json)

## MCP {#mcp}

[McpWiz](../mcpwiz/#mcp) can expose `watchwiz_watch` with WatchWiz installed. Call `{"path":"src","timeout_ms":200,"max_events":10}` to observe one workspace directory and its direct children for a short interval.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.3.4** · **The same path appears twice.** Removing and recreating a file can produce a second creation event within the debounce interval. With `--kind create`, the removal itself stays hidden.

- **No output arrives.** First watch without a filter. Wait for readiness before editing a file. If the mount does not publish native events, use `--poll`.
- **Several records follow one save.** Some editors save via a temporary file and rename. Review the paths and kinds and adjust debounce or filtering.
- **The watch stops before any change.** The timeout starts after the watcher is installed. Extend `--timeout-ms` or omit it during interactive use.
