## Install {#install}

{{online-installer}}

{{packages}}

## Quick start {#quick-start}

Run two warmups followed by ten timed samples of a native executable. This command includes process startup and exit in its timing.

```sh
benchwiz run --warmup 2 --repeat 10 -- benchwiz --version
```

For meaningful comparisons, substitute a representative program and its real arguments. Use a fixed input and repeat the same environment and working directory.

## Recipes {#recipes}

### Compare two command lines {#compare}

Separate command vectors with `:::`. Each round rotates the order to reduce ordering bias. Each child inherits the working directory and environment and runs with stdin, stdout and stderr connected to null.

```sh
benchwiz compare --repeat 20 --json -- benchwiz --version ::: benchwiz --help > benchmark.json
```

Keep the raw samples with the command arguments, program versions, operating system and machine details. Compare the median alongside the median absolute deviation and p95.

### Measure sequential I/O on a particular volume {#storage-io}

Run from the target volume or replace `.` with an existing directory on it. BenchWiz uses an exclusive temporary file and reports a synced write followed by an immediate read. That read can reflect the OS filesystem cache.

```sh
benchwiz io --directory . --size-mib 16 --repeat 5 --json
```

## Reference {#reference}

| Command | Purpose |
| --- | --- |
| `benchwiz run [OPTIONS] -- PROGRAM [ARGS...]` | Time one process. |
| `benchwiz compare [OPTIONS] -- A [ARGS...] ::: B [ARGS...]` | Compare two or more processes. |
| `benchwiz io [OPTIONS]` | Time a sequential write and read. |

Warmup defaults to 2, sample count to 10 and I/O size to 16 MiB. JSON schema version 1 includes `mode`, `warmup`, `repeat` and `benchmarks`. Each benchmark contains `label`, `samples_ns` and `statistics` with median, MAD, p95, min and max in nanoseconds. Comparisons may add `relative_to_first` and I/O adds `bytes_per_sample`. Bad syntax exits with 2. A failed operation or child exits with 1 and produces no report. [Source and benchmark notes](https://github.com/BatchRouter/BenchWiz)

### Read the timing receipts {#benchmark}

In one Windows 11 run on a Ryzen 5 3600 with a Kingston A2000 NVMe SSD, the median 16 MiB write plus sync took 22.40 ms and the immediate read took 4.72 ms. The raw startup run also shows how to report medians when process startup varies widely. [Machine, commands and samples](https://github.com/BatchRouter/BenchWiz/blob/dev/research/startup-and-io/README.md)

## MCP {#mcp}

[McpWiz](../mcpwiz/#mcp) exposes `benchwiz_read_report` to read a saved schema-1 report under 2 MiB. Pass `{"path":"benchmark.json"}`. To run a small temporary-file measurement, enable `--allow-write`, install the BenchWiz CLI and call `benchwiz_io` with `{"size_mib":1,"repeat":1,"warmup":0}`.

## Troubleshooting {#troubleshooting}

- **A command cannot run.** Supply the actual executable and arguments. BenchWiz passes argv directly without interpreting redirects, pipes or shell built-ins. On Windows choose an EXE or COM executable. On Unix an executable script can specify its interpreter in a shebang.
- **Run stops without a report.** Run the child directly first, since BenchWiz suppresses child output while timing it.
- **Samples have high variance.** Check for competing activity and report the full distribution. For I/O, compare measurements on the same filesystem and cache conditions.
