## Install {#install}

{{packages}}

## Quick start {#quick-start}

Run from a project with a `src` folder. GrepWiz prints each matched line with its path and line number. To find a filename you remember, [search indexed filenames with SearchWiz](../searchwiz/#quick-start).

```sh
grepwiz --literal TODO ./src
```

Pipe text as standard input with `-`, or omit paths when stdin is piped.

```powershell
'INFO startup', 'ERROR device offline' | grepwiz --ignore-case error -
```

## Recipes {#recipes}

### Search code with context {#context}

Use quotes so your shell passes the pattern rather than expanding it. GrepWiz follows ignore rules by default. Repeat `--glob` to add path filters.

```sh
grepwiz -C 2 'error|warning' ./logs
grepwiz -g '*.rs' 'fn\s+main' .
```

### Preview replacements {#replace-preview}

The pattern captures `widget` as group 1 and previews `widget_new` on matching lines. Single quotes preserve the dollar sign in POSIX shells and PowerShell. GrepWiz leaves the files intact.

```sh
grepwiz --replace '${1}_new' '(widget)_old' ./src
```

### Stream structured matches {#json-lines}

```sh
grepwiz --json --max-matches 20 -g '*.rs' 'fn\s+main' .
```

Each line is independent JSON. Match and context records include `type`, `path`, `line_number` and `text`. Match records include half-open byte ranges in `submatches` and include `replacement` when requested. Error records contain `path` and `message`. A global matching-line cap ends output at the last matched line.

## Reference {#reference}

| Option | Effect |
| --- | --- |
| `-F` / `--literal` | Search for fixed text. |
| `-i` / `--ignore-case` | Ignore case. |
| `-C N`, `-B N`, `-A N` | Show context on both sides, before or after a match. |
| `-g GLOB` / `--glob GLOB` | Filter by a repeatable glob. |
| `--hidden` / `--no-ignore` | Include hidden entries or bypass ignore rules. |
| `--threads N` | Set search worker count. |

Exit codes are 0 when a line matched, 1 when no lines matched and 2 on error. GrepWiz skips symlinks by default and stops a byte stream at its first NUL. The regex engine supports common expressions and captures. Patterns requiring a backreference or lookaround need a different engine. [Source and syntax](https://github.com/BatchRouter/GrepWiz)

### Search benchmarks {#benchmark}

On a Ryzen 5 3600 running Windows 11 with an NVMe SSD, the 128 MiB log workload ran each search nine times with a warm cache and checked that every tool emitted the same matches. GrepWiz's median directory regex time was 77.95 ms, compared with 85.06 ms for ripgrep 15.2.0 and 195.55 ms for GNU grep 3.0. GNU grep was faster on the single-file workloads. [Method, timings and receipts](https://github.com/BatchRouter/GrepWiz/blob/dev/benchmarks/README.md)

## MCP {#mcp}

Development [McpWiz](../mcpwiz/#mcp) discovers the GrepWiz executable and can expose `grepwiz_search`. An example tool call is `{"pattern":"TODO","path":"src","literal":true,"limit":20}`. The client receives bounded read-only search records.

## Troubleshooting {#troubleshooting}

- **A file was skipped.** Check whether it is hidden, ignored or a symlink. Start with an explicit ordinary file, then review the glob and ignore settings.
- **A script treats no matches as a failure.** Handle status 1 as the empty case and status 2 as an error. When using JSON, read each output line as a separate value.
- **The shell changed a pattern.** Quote globs and expressions, and use `--` when a positional argument starts with a dash.
