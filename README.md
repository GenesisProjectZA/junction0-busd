# junction0-busd

Junction0 Unified System Bus - central IPC daemon for the Junction0 operating system.

## Features

- Unified message bus under one process
- Sub-process crash recovery with automatic regeneration
- TCP listener on port 9553 (configurable)
- Status and version commands

## Build

```bash
cargo build --release
```

## Run

```bash
./target/release/junction0-busd --port 9553
```

## Test

```bash
echo "ping" | nc localhost 9553
echo "version" | nc localhost 9553
echo "status" | nc localhost 9553
```

## Install (Debian/Ubuntu)

```bash
dpkg -i junction0-busd_0.1.0_amd64.deb
systemctl enable junction0-busd
systemctl start junction0-busd
```

## License

MIT OR Apache-2.0
