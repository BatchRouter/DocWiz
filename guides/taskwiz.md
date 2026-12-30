## Install {#install}

TaskWiz monitors processes on Windows, macOS and Linux, on x64 and ARM64. It can request termination of eligible processes on Windows and Linux. On macOS, monitoring is read-only.

{{online-installer}}

{{packages}}

The archives contain the `twz` command and its `taskwiz` alias. To run directly from an extracted archive, use `.\twz.exe desktop` in Windows PowerShell or `./twz desktop` in a macOS or Linux terminal.

## Quick start {#quick-start}

Run `twz desktop` for the desktop monitor. Click **CPU** or **Memory** in the process table to sort by that measure. Click the same header again to reverse the order. Use **Search name or PID** to narrow the list and select a row to inspect the PID, parent PID, status, executable path and resource use. Use the pause button to hold the current view and resume when you want fresh measurements.

In an interactive terminal, run `twz` or `twz tui`. Press **/** to filter by name or PID, then **Enter** to keep the filter. Use **↑** and **↓** to select a process and **Enter** again for details. Press **Esc** to return to the list, **←** and **→** to choose a sort column, **r** to reverse the sort, and **p** to pause or resume the list. Press **?** for shortcuts and **q** to quit from the list.

## Recipes {#recipes}

### Try the monitors with simulated activity {#demo}

Open either view in demo mode and search for `TaskWiz`. Compare CPU and memory sorting, then open the process details. All activity in this mode is simulated and the end action is disabled.

```sh
twz tui --demo
twz desktop --demo
```

### Save a read-only process snapshot {#json-snapshot}

Save a live sample to a JSON file for inspection in another tool. The example creates or replaces `processes.json` in the current folder.

```sh
twz list --json > processes.json
```

Use the demo sample below to try filtering, sorting and limiting the output without collecting local process information. Names are matched case-insensitively and PIDs as text. Check the returned PID exactly if you intend to identify a specific process.

```sh
twz list --demo --filter taskwiz --sort memory --limit 3 --json
```

### Review the End Task prompt safely {#end-task}

On Windows or Linux, start a disposable process from a separate terminal with your normal user account. On Windows, run this PowerShell command to open a ping window and print its PID.

```powershell
(Start-Process ping.exe -ArgumentList '-t', '127.0.0.1' -PassThru).Id
```

On Linux, print the PID and replace the shell process with a five-minute sleep.

```sh
sh -c 'printf "%s\n" "$$"; exec sleep 300'
```

Keep the test process's terminal available so you can stop it with **Ctrl+C** if needed.

1. Use live mode and filter for the recorded PID. Check that the selected row has that exact PID and the expected process name. If the test process is missing, restart it and record the new PID before continuing.
2. Select the row. In the desktop app, open **End process** from **Process details**. In the terminal monitor, close the details view. If the list is paused, press **p** to resume. Check the selected process again and press **Delete** to open **End Task**.
3. Check the name and PID in the prompt. Choose **Cancel** on the desktop or press **N** or **Esc** in the terminal to leave the test process running. To complete the test, reopen the prompt for that same disposable process and choose **End process** or press **Y**.
4. Watch the process list and the original terminal. A successful request can take time to show up in the list. On Linux, TaskWiz sends SIGTERM and the process can handle or ignore it. On Windows, the end action force-stops the process and can lose unsaved work. Use an app's normal close action for work you want to keep.

## Reference {#reference}

| Command | Behavior |
| --- | --- |
| `twz` | Opens the terminal monitor when stdin and stdout are interactive. Otherwise prints one text snapshot. |
| `twz tui` | Opens the terminal monitor. Requires an interactive terminal. |
| `twz desktop` | Opens a desktop window in a graphical session. |
| `twz list [--json] [--filter QUERY] [--sort FIELD] [--limit N]` | Samples once and exits. Sort fields are `name`, `pid`, `cpu`, `memory`, `read` and `write`. CPU is the default. |
| `twz --help` | Lists the commands and the global `--demo` option. |

### Read the resource measurements {#metrics}

Process CPU is a percentage of the whole computer's logical CPU capacity. Process memory is resident memory in bytes. Read and write rates are bytes per second derived from the process counters the operating system exposes. Wait for another sample when a process has just appeared. A zero rate can reflect an idle process or missing usable counter data.

JSON includes `cpu`, `memory_used`, `memory_total` and a `tasks` array. Each task includes `id.pid`, `id.started`, `name`, `parent`, `status`, `path`, `cpu`, `memory`, `read_per_sec`, `write_per_sec` and `can_end`. The start value is an OS-specific identity value. The live snapshot can include executable paths and process names from your computer.

### Understand process eligibility {#end-eligibility}

Both interactive monitors recheck the selected process's identity. TaskWiz blocks ending itself, system processes it recognizes as protected, and targets it cannot verify. Windows requires termination access and the same interactive session, and excludes critical and protected processes. Linux requires a matching `/proc` PID namespace, pidfd support and a process owned by the current non-root user. The end action applies to one process. `twz list`, `--demo` and macOS monitoring are read-only.

[TaskWiz source and release notes](https://github.com/BatchRouter/TaskWiz/releases/tag/v0.3.3)

## Troubleshooting {#troubleshooting}

- **Unreleased 0.3.4** · **A process name contains escape sequences.** The terminal escapes control and text direction characters and ignores them in search. Decoding the JSON output preserves the original process name.

- **The terminal monitor asks for an interactive terminal.** Run it in a terminal with keyboard input and screen output. Use `twz list --json` for pipes, redirected output or scripts.
- **The desktop window does not open.** Use a graphical session and the matching portable archive. On Linux, check that X11 or Wayland and the OpenGL/EGL runtime are available. For a terminal-only source build, use `twz tui` or `twz list`.
- **A process path or resource field is missing.** The operating system controls which details TaskWiz can read. A process may have exited between samples. Clear the filter and let the view refresh.
- **End process is unavailable or the request fails.** On the desktop, resume updates first. Exit demo mode on Windows or Linux, and check [process eligibility](#end-eligibility). If a process has exited or its PID has been reused, select and review the current row. On Linux, use your normal user account and check that pidfds are available in your environment.
