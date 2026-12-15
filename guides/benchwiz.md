## Install {#install}

{{online-installer}}

{{packages}}

## Quick start {#quick-start}

Run two warmups followed by ten timed samples of a native executable. This command includes process startup and exit in its timing.

```sh
bwiz run --warmup 2 --repeat 10 -- benchwiz --version
```

For meaningful comparisons, substitute a representative program and its real arguments. Use a fixed input and repeat the same environment and working directory.

## Recipes {#recipes}

### Establish a desktop I/O baseline {#desktop}

Open the benchmark workspace with `bwiz desktop`. Choose **File I/O** and browse to an existing scratch folder on the drive you want to measure. Set the size to 16 MiB, **Trials** to 5 and **Warmups** to 2. Choose **Run benchmark**. Review synced write and immediate read separately, then choose **Export JSON** and keep the result with your machine and filesystem details. Ctrl+Enter starts a benchmark (Cmd+Enter on macOS), Escape cancels it, and Ctrl+E or Cmd+E exports the report.

In the terminal, `bwiz` also opens the workspace when stdin and stdout are both interactive. `benchwiz` remains available for scripts. Use `bwiz run` or its `command` alias for a single program, `compare` for several, and `io` for storage.

The allowed ranges are 0–10,000 warmups, 1–10,000 recorded samples and 1–256 MiB per I/O round. With no directory specified, I/O uses your operating system's temporary directory. If you mean to test a specific drive, pass that drive's directory explicitly.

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
- **Samples have high variance.** Check for competing activity and report the full distribution. For I/O, compare measurements on the same filesystem and cache conditions.
