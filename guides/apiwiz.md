## Install {#install}

{{online-installer}}

{{packages}}

## Quick start {#quick-start}

Use a scratch directory with a file named `status.json` containing `{"ok":true}`. From that directory, start Python's file server bound to the local computer.

```sh
python -m http.server 8000 --bind 127.0.0.1
```

Use `python3` if your system exposes Python under that name. In another terminal, send a GET request and read the reported status, headers and body. Stop the test server with Ctrl+C when finished.

```sh
awz GET http://127.0.0.1:8000/status.json --json
```

Launch `awz` without arguments for the desktop app. Enter the same method and URL, then use **Send** to inspect the response. A 404 or 500 is a received HTTP response and includes its status and body.

## Recipes {#recipes}

### Distinguish an HTTP response from a connection failure {#status-codes}

With the example server running, request a filename that does not exist.

```sh
awz GET http://127.0.0.1:8000/missing.json --json
```

The JSON shows status 404 and the process exits 0 because the server returned a response. Stop the file server and repeat the same command. ApiWiz now reports a transport error and exits 1. Check the report's HTTP status in scripts that treat only successful HTTP responses as success.

Use `awz desktop` to send either request from the desktop app. `awz` and the existing `apiwiz` launcher also open the desktop without arguments. Keep `awz GET …` or `awz run …` explicit in scripts.

### Set response limits before sending {#settings-search}

In the desktop app, open **Settings** or press Ctrl+, (Cmd+, on macOS). Press Ctrl+F (Cmd+F on macOS) and search for `timeout` or `maximum body`. **Requests** controls how long ApiWiz waits, and **Response** controls how much of the body it retains and whether it prefers formatted JSON. The new options apply to the next request.

### Send query parameters and headers {#request-fields}

Quote each key and value pair so the shell passes it as one argument. This command uses the same local test server.

```sh
awz GET http://127.0.0.1:8000/status.json --query 'page=1' --header 'Accept:application/json' --json
```

For an API that accepts JSON, use `--json-body` with valid JSON, `--data` for ordinary text, or `--body-file` to read a request body from a file. Choose one body option per request.

### Run a named collection request {#collection}

Save this as `collection.json`. The **status** request reads the test file and uses `{{BASE_URL}}` as a placeholder.

```json
{
  "requests": [
    {
      "name": "status",
      "request": {
        "method": "GET",
        "url": "{{BASE_URL}}/status.json"
      }
    }
  ]
}
```

Save the environment below as `environment.json`.

```json
{
  "variables": {
    "BASE_URL": "http://127.0.0.1:8000"
  }
}
```

```sh
awz run collection.json status --env environment.json --json
```

Use collection environment files for shareable values such as service URLs. To use a process environment variable in a collection, explicitly allow its name with `--allow-env VAR`. For a direct request, `--bearer-env VAR` or the paired `--basic-user-env VAR` and `--basic-password-env VAR` flags allow the named credentials. Keep credential values out of the collection.

## Reference {#reference}

| Form or option | Effect |
| --- | --- |
| `awz METHOD URL [OPTIONS]` | Send a request. `awz request METHOD URL` is equivalent. |
| `awz run COLLECTION NAME [OPTIONS]` | Send a named request from a JSON collection. |
| `--query NAME=VALUE` / `--header NAME:VALUE` | Add repeatable query or header fields. |
| `--data TEXT` / `--json-body JSON` / `--body-file PATH` | Choose the request body. |
| `--env PATH` | Load a JSON environment for placeholder resolution. |
| `--allow-env VAR` | Allow a named process environment variable for this request. Repeat to allow several. |
| `--timeout SECONDS` / `--max-body-bytes N` | Bound time and captured response bytes. Defaults are 30 seconds and 4 MiB. |
| `--json` | Print a structured response with the request URL template, status, headers, body text, captured byte count, elapsed milliseconds and truncation flag. |

For response bodies containing invalid UTF-8, structured output also includes `body_base64` with the captured bytes. The response shows redirects to the caller. HTTPS verifies certificates. A received HTTP response returns exit status 0 including 4xx or 5xx. Status 1 reports a transport, request or file error, and status 2 reports incorrect CLI usage. [Source and verification](https://github.com/BatchRouter/ApiWiz)

### Allow a GET from an MCP client {#mcp}

For a verified service, configure [McpWiz](../mcpwiz/#api-get) with the exact nonsecret URL. Send `apiwiz_get` with `{"url":"http://127.0.0.1:8000/status.json"}` to read the response from the local example above. Redirects are disabled.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.3.4** · **The expanded request is too large.** Remove repeated parameters or headers from the template and retry. ApiWiz checks the encoded URL (64 KiB), header count (1,024) and combined header names and values (32 MiB) before sending.

- **No response is received.** Check the URL, whether the server is listening, and whether the request timed out. Raise `--timeout` only if the expected operation needs longer.
- **A redirect or HTTP error appears.** Inspect the status and headers. Confirm the URL and method, and review the service's response before sending another request.
- **A placeholder has no value.** Match its case in the loaded environment file or allow the process variable explicitly with `--allow-env`. ApiWiz resolves values before sending the request.
- **The response says it is truncated.** The server returned more bytes than you chose to capture. Raise `--max-body-bytes` if the full response fits your workflow.
