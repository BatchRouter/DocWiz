## Install {#install}

{{online-installer}}

{{packages}}

The programs are not signed by Microsoft or Apple, so your system can warn when you open one. On Linux you need glibc 2.35 or later and OpenGL.

## Quick start {#quick-start}

To benchmark your PC, open **BenchWiz** from the Windows Start menu or run `bwiz desktop`.

1. Close busy programs. Type a **Profile** name if you like, such as "Studio PC".
2. Choose **1080p**, **1440p** or **4K** for the 3D scenes, and 1, 3 or 5 passes. The defaults are 1440p and one pass.
3. Choose **Run full test**. It runs all ten tests. A pass can take about a minute, depending on your graphics card and screen. Keep the window visible during the GPU tests.
4. Read the report. **Esc** cancels a run, and a cancelled run is not saved.

To time a command in the terminal, run two warmups followed by ten timed samples of a native executable. This command includes process startup and exit in its timing.

```sh
bwiz run --warmup 2 --repeat 10 -- benchwiz --version
```

For meaningful comparisons, substitute a representative program and its real arguments. Use a fixed input and repeat the same environment and working directory.

## Recipes {#recipes}

### Run part of the hardware suite {#hardware}

On **Benchmarks**, use the button for CPU, memory, storage or GPU to run those tests only. Choose **Customize** to pick any tests, including a single 3D scene. A complete component gets its own score. Only a run with all ten tests in every pass gets a system score.

With three or five passes, each result is the median. Consistency is the slowest rate divided by the fastest. It does not prove that a PC is stable over long periods.

### Compare and share results {#share}

**History** lists your runs. Open one and use **Compare with** to set it against another run with the same tests, resolution and pass count. **Leaderboard** ranks complete runs for the chosen resolution and pass count.

Choose **Export JSON** in a report and send the file to a friend. They use **Import run** to add it, with no upload or account. Imported results are marked unverified, since anyone can edit a file. **Local only** hides them. The file holds the profile name, date, processor and graphics names, memory size and measurements.

### Time file I/O in the desktop app {#desktop}

Open the app with `bwiz desktop`, then choose **Tools** and **File I/O**. Use **Browse for folder** to pick an existing scratch folder on the drive you want to measure. Set **File size** to 16 MiB, **Trials** to 5 and **Warmups** to 2. Choose **Run benchmark**. Review synced write and immediate read separately, then choose **Export JSON** and keep the result with your machine and filesystem details. Ctrl+Enter starts a benchmark (Cmd+Enter on macOS), Escape cancels it, and Ctrl+E or Cmd+E exports the report. **Command** and **Compare** are also under **Tools**. These reports do not change hardware scores.

In the terminal, `bwiz` also opens the workspace when stdin and stdout are both interactive. `benchwiz` remains available for scripts. Use `bwiz run` or its `command` alias for a single program, `compare` for several, and `io` for storage.

The allowed ranges are 0 to 10,000 warmups, 1 to 10,000 recorded samples and 1 to 256 MiB per I/O round. With no directory specified, I/O uses your operating system's temporary directory. If you mean to test a specific drive, pass that drive's directory explicitly.

### Compare two command lines {#compare}

Separate command vectors with `:::`. Each round rotates the order to reduce ordering bias. Each child inherits the working directory and environment and runs with stdin, stdout and stderr connected to null.

```sh
bwiz compare --repeat 20 --json -- benchwiz --version ::: benchwiz --help > benchmark.json
```

Keep the raw samples with the command arguments, program versions, operating system and machine details. Compare the median alongside the median absolute deviation and p95.

### Measure sequential I/O on a particular volume {#storage-io}

Run from the target volume or replace `.` with an existing directory on it. BenchWiz uses an exclusive temporary file and reports a synced write followed by an immediate read. That read can reflect the OS filesystem cache.

```sh
bwiz io --directory . --size-mib 16 --repeat 5 --json
```

## Reference {#reference}

### Hardware tests {#tests}

- **CPU.** Single-core compute, multi-core compute (up to 64 logical processors) and image filtering.
- **Memory.** Bandwidth and random access.
- **Storage.** Synced write and buffered read.
- **GPU.** Three 3D scenes: Ember Strait, Ion Orrery and Verdant Array (76,800 pillars).

Higher is better for every test. Scores compare your rates with fixed reference rates. They are not percentiles, and drivers, load, cache and power limits change them. The GPU tests need hardware-accelerated OpenGL 3.3 or OpenGL ES 3.0. Storage tests use the OS temporary folder and write up to 320 MiB per pass. A buffered read can reflect memory speed. To measure another drive, use **Tools** and **File I/O**.

History is saved in `%LOCALAPPDATA%\BenchWiz\history-v2.json` on Windows, `~/Library/Application Support/BenchWiz/history-v2.json` on macOS and `~/.local/share/BenchWiz/history-v2.json` on Linux, or under `$XDG_DATA_HOME`. It holds up to 1,000 runs. [Hardware guide and scoring](https://github.com/BatchRouter/BenchWiz/blob/v0.4.0/HARDWARE.md)

### Commands {#commands}

| Command | Purpose |
| --- | --- |
| `bwiz run [OPTIONS] -- PROGRAM [ARGS...]` | Time one process. |
| `bwiz compare [OPTIONS] -- A [ARGS...] ::: B [ARGS...]` | Compare two or more processes. |
| `bwiz io [OPTIONS]` | Time a sequential write and read. |

Warmup defaults to 2, sample count to 10 and I/O size to 16 MiB. JSON schema version 1 includes `mode`, `warmup`, `repeat` and `benchmarks`. Each benchmark contains `label`, `samples_ns` and `statistics` with median, MAD, p95, min and max in nanoseconds. Comparisons may add `relative_to_first` and I/O adds `bytes_per_sample`. Bad syntax exits with 2. A failed operation or child exits with 1 and produces no report. [Source and benchmark notes](https://github.com/BatchRouter/BenchWiz)

### Read the timing receipts {#benchmark}

In one Windows 11 run on a Ryzen 5 3600 with a Kingston A2000 NVMe SSD, the median 16 MiB write plus sync took 22.40 ms and the immediate read took 4.72 ms. The raw startup run also shows how to report medians when process startup varies widely. [Machine, commands and samples](https://github.com/BatchRouter/BenchWiz/blob/dev/research/startup-and-io/README.md)

## MCP {#mcp}

[McpWiz](../mcpwiz/#mcp) exposes `benchwiz_read_report` to read a saved schema-1 report under 2 MiB. Pass `{"path":"benchmark.json"}`. To run a small temporary-file measurement, enable `--allow-write`, install the BenchWiz CLI and call `benchwiz_io` with `{"size_mib":1,"repeat":1,"warmup":0}`.

## Troubleshooting {#troubleshooting}

- **A command cannot run.** Supply the actual executable and arguments. BenchWiz passes argv directly without interpreting redirects, pipes or shell built-ins. On Windows choose an EXE or COM executable. On Unix an executable script can specify its interpreter in a shebang.
- **Run stops without a report.** Run the child directly first, since BenchWiz suppresses child output while timing it.
- **GPU tests do not run.** Install your graphics driver. A software renderer cannot produce a full system score. A lower resolution helps on older graphics cards, or run the CPU, memory and storage tests only.
- **Samples have high variance.** Check for competing activity and report the full distribution. For I/O, compare measurements on the same filesystem and cache conditions.
