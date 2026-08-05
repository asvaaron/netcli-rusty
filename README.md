# netcli

A small learning project: a CLI that lists your network interfaces,
scans your local subnet for active devices, and runs a basic download
speed test.

## Build & run

```bash
cargo build
cargo run -- interfaces
cargo run -- scan
cargo run -- scan --timeout 300
cargo run -- speedtest
cargo run -- speedtest --url https://speed.hetzner.de/100MB.bin
```

Or build a release binary and run it directly:

```bash
cargo build --release
./target/release/netcli scan
```

## How it's organized

- `src/main.rs` — CLI definition (via `clap`) and command dispatch.
- `src/interfaces.rs` — lists local network interfaces; no networking
  calls, a good file to read first.
- `src/scan.rs` — concurrently pings every host on your /24 subnet
  using `tokio::spawn`, and prints who's alive.
- `src/speedtest.rs` — streams a file download and reports Mbps.

## Suggested next steps (in rough difficulty order)

1. Add a `--json` output flag so `scan` and `speedtest` can be scripted.
2. Add reverse DNS lookups in `scan.rs` (`tokio::net::lookup_host` or
   the `hickory-resolver` crate) so devices show hostnames, not just IPs.
3. Add an upload leg to the speedtest (POST a chunk of random bytes to
   a test endpoint and time it).
4. Replace the system `ping` shell-out in `scan.rs` with real ICMP via
   the `surge-ping` crate (note: this needs elevated privileges/raw
   sockets on most OSes, which is itself a good rabbit hole).
5. Add a `--live` mode with a `ratatui` dashboard that keeps rescanning
   the subnet and shows an updating table.
6. Write a couple of unit tests for `interfaces::guess_local_v4_prefix`
   using a fake list of interfaces instead of the real OS ones.

## Notes on the dependencies

- `clap` (derive API) — declarative CLI parsing, arguably the best
  version of this experience in any language.
- `tokio` — async runtime; used here mainly for concurrency in `scan.rs`
  and streaming in `speedtest.rs`.
- `reqwest` — HTTP client for the speedtest download.
- `if-addrs` — cross-platform local network interface info.
- `comfy-table` / `indicatif` — terminal table + progress bar, purely
  cosmetic but make the CLI feel polished.
- `anyhow` — ergonomic error handling so every function doesn't need a
  custom error enum while you're still learning.
