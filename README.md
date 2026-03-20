# Rustwitness

A fast, reliable web screenshot tool for security professionals. Rust rewrite of [gowitness](https://github.com/sensepost/gowitness) with full feature parity, better error handling, and single-binary deployment.

## Features

- **5 scan modes** — single URL, file/stdin, CIDR range, nmap XML, nessus XML
- **CDP screenshots** — Chrome DevTools Protocol via chromiumoxide
- **HTTP preflight** — captures status, headers, TLS certs, redirects, page title
- **Technology detection** — bundled Wappalyzer rules (~50 technologies)
- **Dual storage** — SQLite (default) and PostgreSQL
- **Multiple outputs** — database, JSONL, CSV, stdout (simultaneously)
- **Web UI** — embedded gallery with search, detail view, dark mode
- **REST API** — full CRUD with OpenAPI/Swagger docs at `/swagger/`
- **Reliability** — per-URL error isolation, Chrome crash recovery, graceful shutdown
- **Single binary** — UI assets compiled in, no runtime file dependencies

## Installation

### From source (requires Rust 1.75+)

```bash
git clone https://github.com/youruser/rustwitness.git
cd rustwitness
cargo install --path .
```

### Build only

```bash
cd rustwitness
cargo build --release
# Binary at target/release/rustwitness (37MB)
```

Make sure `~/.cargo/bin` is in your PATH:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

### Requirements

- **Rust 1.75+** for building
- **Chrome or Chromium** for screenshots (not needed for `--preflight-only` mode)
  - macOS: `brew install --cask google-chrome`
  - Linux: `apt install chromium-browser`
  - Or use `--chrome-path /path/to/chrome` to specify location

## Quick Start

```bash
# Screenshot a single URL
rustwitness scan single --url "https://example.com"

# Preflight only (no Chrome needed — just HTTP metadata + tech detection)
rustwitness scan single --url "https://example.com" --preflight-only

# Scan URLs from a file
rustwitness scan file -f urls.txt

# Pipe from stdin
cat urls.txt | rustwitness scan file -f -

# View results in the web UI
rustwitness server
# Open http://127.0.0.1:7171
```

## Usage

### Scan Commands

```bash
# Single URL
rustwitness scan single --url "https://example.com"

# File input (one URL per line, skips comments and blank lines)
rustwitness scan file --input-file targets.txt

# Stdin
echo "https://example.com" | rustwitness scan file -f -

# CIDR range
rustwitness scan cidr --cidr 192.168.1.0/24 --ports 80,443,8080,8443

# Nmap XML output
rustwitness scan nmap --input-file scan.xml --open

# Nessus XML output
rustwitness scan nessus --input-file scan.nessus
```

### Scan Options

| Flag | Default | Description |
|------|---------|-------------|
| `-t, --threads` | 6 | Concurrent workers |
| `--timeout` | 30 | Navigation timeout (seconds) |
| `--delay` | 0 | Wait before screenshot (seconds) |
| `--resolution` | 1440x900 | Viewport size |
| `--max-redirects` | 10 | Max HTTP redirects to follow |
| `--destination` | ./screenshots | Screenshot output directory |
| `--user-agent` | rustwitness/0.1.0 | Custom user-agent string |
| `--header` | — | Custom header (repeatable, format: `Key:Value`) |
| `--proxy` | — | HTTP/SOCKS5 proxy (`http://user:pass@host:port`) |
| `--chrome-path` | auto-detect | Path to Chrome binary |
| `--chrome-wss` | — | Connect to existing Chrome via WebSocket |
| `--preflight-only` | false | Skip browser, only run HTTP + tech detection |
| `--skip-existing` | false | Skip URLs already in the database |
| `--retry-failed` | false | Re-scan previously failed URLs |
| `--tech-file` | bundled | Custom Wappalyzer rules JSON file |

### Output Options

Multiple outputs can be enabled simultaneously:

```bash
# Write to database (on by default) + JSONL + stdout
rustwitness scan file -f urls.txt --write-jsonl --write-stdout

# Write CSV, disable database
rustwitness scan file -f urls.txt --write-csv results.csv --no-db

# Custom database location
rustwitness scan file -f urls.txt --db-uri "sqlite://custom.sqlite3?mode=rwc"

# PostgreSQL
rustwitness scan file -f urls.txt --db-uri "postgres://user:pass@localhost/rustwitness"
```

| Flag | Default | Description |
|------|---------|-------------|
| `--db-uri` | sqlite://rustwitness.sqlite3?mode=rwc | Database URI |
| `--no-db` | false | Disable database writing |
| `--write-jsonl` | — | Write JSONL (optional path, default: rustwitness.jsonl) |
| `--write-csv` | — | Write CSV (optional path, default: rustwitness.csv) |
| `--write-stdout` | false | Print results to stdout |

### Nmap-Specific Options

```bash
# Only open ports
rustwitness scan nmap --input-file scan.xml --open

# Filter by service name
rustwitness scan nmap --input-file scan.xml --service-contains http --service-contains https
```

### CIDR-Specific Options

```bash
# Custom ports
rustwitness scan cidr --cidr 10.0.0.0/16 --ports 80,443,8080,8443

# Override safety limit (default: 65536 IPs)
rustwitness scan cidr --cidr 10.0.0.0/8 --ports 80 --cidr-max 1000000 --force
```

### Report Server

```bash
# Start with defaults (127.0.0.1:7171)
rustwitness server

# Custom bind address and port
rustwitness server --host 0.0.0.0 --port 8080

# With PostgreSQL backend
rustwitness server --db-uri "postgres://user:pass@localhost/rustwitness"

# Behind a reverse proxy at /rustwitness/
rustwitness server --base-path /rustwitness
```

| Flag | Default | Description |
|------|---------|-------------|
| `--host` | 127.0.0.1 | Bind address |
| `--port` | 7171 | Bind port |
| `--db-uri` | sqlite://rustwitness.sqlite3?mode=rwc | Database URI |
| `--screenshot-dir` | ./screenshots | Screenshot directory |
| `--base-path` | — | URL prefix for reverse proxy |
| `--enable-submit` | false | Enable POST /api/screenshot endpoint |

### Database Management

```bash
# Show statistics
rustwitness db stats

# Export all results
rustwitness db export --format jsonl
rustwitness db export --format csv --output results.csv

# Clean old results
rustwitness db clean --older-than 30

# Migrate from gowitness database
rustwitness db migrate --from gowitness.sqlite3
```

## REST API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/ping` | Health check (returns "pong") |
| GET | `/api/results?page=1&per_page=20` | Paginated results list |
| GET | `/api/results/:id` | Full result detail |
| GET | `/api/results/:id/screenshot` | Screenshot image (PNG/PDF) |
| GET | `/api/search?q=QUERY` | Search with operators |
| GET | `/api/stats` | Result statistics |
| DELETE | `/api/results/:id` | Delete result and screenshot |
| POST | `/api/screenshot` | Trigger screenshot (requires `--enable-submit`) |
| GET | `/swagger/` | OpenAPI/Swagger documentation |

### Search Operators

```
title:Dashboard          # Page title contains "Dashboard"
tech:Nginx               # Detected technology
header:cloudflare        # Response header contains value
body:password            # Response body contains text
p:200                    # HTTP status code
login                    # Free text (searches URL, title)
title:Login tech:WordPress p:200   # Combined operators
```

## Output Formats

### JSONL

Each line is a self-contained JSON object with all nested data:

```json
{
  "url": "https://example.com",
  "final_url": "https://www.example.com/",
  "response_code": 200,
  "title": "Example Domain",
  "perception_hash": "a1b2c3d4e5f6a7b8",
  "headers": [{"key": "server", "value": "nginx/1.24"}],
  "tls": {"subject_cn": "example.com", "issuer_cn": "Let's Encrypt"},
  "technologies": [{"name": "Nginx", "version": "1.24", "category": "Web servers"}]
}
```

### CSV

Flat format with pipe-delimited technologies:

```
url,final_url,response_code,title,technologies,...
https://example.com,https://www.example.com/,200,Example Domain,Nginx 1.24|jQuery 3.6,...
```

## Architecture

```
Input → Parser → Scanner (tokio task pool) → [Preflight + Browser] → Writers → Storage
```

- **Parsers** — file, CIDR, nmap XML, nessus XML
- **Preflight** — async HTTP with reqwest (headers, TLS, title, redirects)
- **Browser** — Chrome CDP screenshots with DOM/console/network capture
- **Tech Detection** — Wappalyzer regex matching on headers, body, scripts
- **Writers** — independent fan-out to DB, JSONL, CSV, stdout
- **Storage** — SQLite or PostgreSQL via sqlx with compile-time checked queries
- **Server** — axum with embedded UI (rust-embed), OpenAPI via utoipa

### Error Handling

No single URL failure affects other URLs or crashes the process:

- Each screenshot runs in an isolated browser tab
- Chrome crash detection with automatic restart
- Failed URLs recorded with error reason (queryable via `--retry-failed`)
- Writers are independent — JSONL failure doesn't block DB writes
- Graceful shutdown on SIGINT/SIGTERM

## Development

```bash
# Run tests
cargo test

# Run with Chrome-dependent tests
cargo test -- --ignored

# Clippy
cargo clippy -- -D warnings

# Format
cargo fmt --all
```

## License

MIT
