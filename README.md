# meminfo-reporter

A small Rust CLI that reads `/proc/meminfo` and reports memory pressure against warning and critical thresholds. It is meant for quick checks on Linux boxes where installing a monitoring agent is overkill.

## Quick start

```sh
cargo run -- --warn 90
```

Example output:

```text
status=ok used=42.7% available=57.3% swap=0.0%
```

Raise the warning line and lower the critical line when you want earlier feedback:

```sh
cargo run -- --warn 80 --critical 92
```

Exit codes make the command easy to use from a shell prompt or a small health check:

```text
0  pressure is below the warning threshold
1  pressure is at or above the warning threshold
2  pressure is at or above the critical threshold
3  invalid arguments or an unreadable meminfo file
```

## How it works

The tool opens `/proc/meminfo` through a `BufReader` and parses the fields it needs. `MemAvailable` is used when present; older kernels fall back to `MemFree + Buffers + Cached`. Used memory is `MemTotal - MemAvailable`, so the percentage reflects memory the kernel thinks applications can still use.

The report is intentionally short: status, used percentage, available percentage, and swap percentage. No history, no daemon mode, no files written.

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--warn <percent>` | `90` | Warning threshold |
| `--critical <percent>` | `97` | Critical threshold |
| `--meminfo <path>` | `/proc/meminfo` | Alternate meminfo file |
| `-h`, `--help` | | Print usage |

`--warn` must be lower than `--critical`. Percent values are decimal numbers from `0` to `100`.

## Output format

The single output line has stable keys:

```text
status=warning used=91.4% available=8.6% swap=3.1%
```

`status` is one of `ok`, `warning`, or `critical`.

## Project layout

```text
src/main.rs      CLI parsing and exit codes
src/meminfo.rs   BufReader-based /proc/meminfo parsing
src/report.rs    threshold classification and formatting
```

## Development and tests

```sh
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

The crate uses only the Rust standard library and has an empty `[dependencies]` section. The parser tests use an in-memory `Cursor`, so they do not need a real `/proc/meminfo`.

## Limitations

Linux-only because it reads `/proc/meminfo`. Thresholds apply to used memory, not to individual processes. The command is a snapshot, so run it from a timer or loop if you need periodic checks.

## License

MIT. See `LICENSE`.
