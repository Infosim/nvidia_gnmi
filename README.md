# GNMI Server for GPUs

This repository contains the code for a gnmi server that exposes GPU telemetry (Nvidia via NVML, AMD via sysfs).
The project is build with Rust, so you need a working Rust toolchain (preferably `stable`) installed.
It's best to use [rustup](https://rustup.rs/).

For a production build it's advised to use [`cross`](https://github.com/cross-rs/cross) to build the project to improve compatibility with different Distros or Windows versions.

## Setup

```bash
# clone the repository
git clone https://github.com/Infosim/nvidia_gnmi.git
cd nvidia_gnmi

# build the project in dev mode (optional)
cargo build

# run the project in dev mode
cargo run

# build locally in release mode
cargo build --release

# build with cross for improved compatibility
cross build --target x86_64-unknown-linux-gnu --release
```

## Usage

The server listens on port `57400` (the standard gNMI port). If `username`/`password` credentials are
given, they are checked against the `username`/`password` gRPC metadata headers on every request;
without them, every request is accepted (a warning is logged at startup).

```bash
# run without authentication (plaintext gRPC)
cargo run

# run with credentials (plaintext gRPC)
cargo run -- -u <username> -p <password>

# run with TLS (generate certs first)
./generate_tls.sh
cargo run -- -u <username> -p <password> -t ./tls

# run with faked GPU data, useful for development without GPU hardware
cargo run --features fake -- -u <username> -p <password>
```

| Flag | Description |
|------|-------------|
| `-u`, `--username` | Optional username required to authenticate gNMI requests. Must be given together with `--password`. |
| `-p`, `--password` | Optional password required to authenticate gNMI requests. Must be given together with `--username`. |
| `-t`, `--tls-files-folder` | Optional folder containing `server.pem`/`server.key`. If omitted, the server runs without TLS. |
| `-P`, `--port` | Port to listen on. Defaults to `57400` (the standard gNMI port). |

## Telegraf integration

GPU telemetry can be collected via Telegraf's [`inputs.gnmi`](https://github.com/influxdata/telegraf/tree/master/plugins/inputs/gnmi)
plugin. See `telegraf.conf` for an example configuration that subscribes to `/gpus/gpu[pci_bus_id=*]`
and writes the results to a JSON file.

## Deployment

The server is deployed as a Docker container, published to the Harbor project `harbor.infosim.net/research` (requires `docker login harbor.infosim.net`).

```bash
# build and push a new image (reads version from gnmi_server/Cargo.toml)
./build-and-push.sh
```

`docker-compose.yaml` references the published image and is used to run the server on deployment hosts:

```bash
docker compose pull
docker compose up -d
```

## Integration into StableNet

See [StableNet Deployment](./stablenet_deployment/README.md)
