# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

A gRPC/gNMI server that exposes GPU telemetry (Nvidia via NVML, AMD via sysfs). It listens on port 57400 (the standard gNMI port) and serves GPU metrics (memory, power, PCIe link, utilization). It integrates with Infosim StableNet for monitoring.

## Commands

```bash
# Development build and run (requires an Nvidia GPU + NVML, or AMD GPU)
cargo build
cargo run -- -u <username> -p <password>

# Run with TLS (generate certs first with ./generate_tls.sh)
cargo run -- -u <username> -p <password> -t ./tls

# Run with faked GPU data (no hardware needed)
cargo run --features fake -- -u <username> -p <password>

# Release build
cargo build --release

# Production build via cross (for improved distro compatibility)
cross build --target x86_64-unknown-linux-gnu --release

# Format (rustfmt.toml uses nightly-only options; stable `cargo fmt` reformats unrelated code)
cargo +nightly fmt

# Lint
cargo clippy
```

## Workspace layout

This is a Cargo workspace with three crates:

| Crate | Purpose |
|-------|---------|
| `yang_macros` | Proc-macro crate — derives `YangContainer` trait |
| `yang_model` | gNMI protobuf types + YANG traversal traits |
| `gnmi_server` | The server binary |

## Architecture

### YANG model layer (`yang_model`)

The YANG data model is represented as a tree of Rust structs implementing the `YangElement` trait. There are three building blocks:

- **`YangLeaf<T>`** — a scalar value (leaf node). Wraps primitives like `u8`, `u32`, `f64`, `String`.
- **`YangContainer`** (trait + derive macro) — a struct with named fields, each of which is a `YangElement`. The `#[derive(YangContainer)]` macro auto-generates field name discovery and path traversal.
- **`YangList<T>`** — an ordered list of `YangListContainer` items (items that have a key field). Used for the GPU list keyed by `pci_address`.

Path traversal works by calling `accept_path(walked_path, path_elems)` recursively down the tree. At each node, `walk_path` dispatches to the correct child by matching the next `PathElem` name against field names (containers) or list key (lists).

### Data model (`gnmi_server/src/model.rs`)

Defines the struct hierarchy:

```
GpusOverview
├── driver_version: Option<YangLeaf<String>>
├── count: YangLeaf<u8>
└── gpus: YangList<Gpu>
    └── Gpu
        ├── pci_address: YangLeaf<String>   ← list key
        ├── name, utilization, temperature, fan_speed
        ├── memory: Memory
        ├── power: Power
        └── pcie_link: PcieLink
```

All structs derive `YangContainer`. `Gpu` also implements `YangListContainer` (returns `pci_address` as key).

### GPU data source (`gnmi_server/src/gpus_overview/`)

Selected at compile time via the `fake`/`nvml` features:

- **`nvml.rs`** (`nvml` feature, default): uses `nvml-wrapper` to query the actual NVML library. NVML is optional at runtime: if it can't be loaded (AMD-only host), a warning is logged and only AMD GPUs are served.
- **`amd_sysfs.rs`** (always, unless `fake`): reads AMD GPUs from `/sys/class/drm`; names come from `/usr/share/hwdata/pci.ids` (the Docker image installs `hwdata`). NVML and AMD results are merged; startup fails with `NoGpuFound` only if neither finds a GPU.
- **`faked.rs`** (`--features fake`): generates randomized data using `rand`/`rand_distr` for RTX 4000 Ada and RTX 4090 profiles. Useful for development without GPU hardware.

### gNMI server (`gnmi_server/src/gnmi_impl.rs`)

Implements the gNMI `GNmi` trait (generated from `yang_model/proto/gnmi.proto`):

- `capabilities` — returns supported encoding (JSON) and model info
- `get` — handles prefix + path query against `GpusOverview`
- `subscribe` — supports `ONCE` mode (single snapshot) and `STREAM` mode (spawns a tokio task per subscription at the requested `sample_interval`, default 10 seconds)
- `set` — returns `Unimplemented`

Authentication is handled by `LoginInterceptor` in `main.rs`, which checks `username` and `password` gRPC metadata headers on every request. Credentials are optional (`-u`/`-p` must be given together, non-empty); without them, all requests are accepted. All options except the port can also be set via env vars (`GNMI_USERNAME`, `GNMI_PASSWORD`, `GNMI_TLS_FOLDER`, clap `env` feature); the compose files pass them through from `.env` (unset = absent, empty = error). `GNMI_PORT` in `.env` is only the compose host-port mapping, not a server option.

TLS is optional: if `--tls-files-folder` is passed, it loads `server.pem` and `server.key` from that directory.

## Adding new GPU metrics

1. Add field(s) to the appropriate struct in `gnmi_server/src/model.rs` as `YangLeaf<T>` (or `Option<YangLeaf<T>>` if not available on all hardware).
2. Populate the field in `gnmi_server/src/gpus_overview/nvml.rs` using the `nvml-wrapper` API.
3. Add fake values in `gnmi_server/src/gpus_overview/faked.rs` and the `sampled` module in `model.rs`.
4. Update the YANG model `gpu.yang` and the StableNet telemetry template (`stablenet_deployment/telemetry_template.json`: queries + outputs) if needed.

## Updating the YANG model / schema version

Whenever the data model changes (fields added/removed/changed in `gnmi_server/src/model.rs`), the following three things must be updated together in the same change:

1. **`gpu.yang`** — add a new `revision` entry (dated, newest first) describing the change, and update the actual `container`/`leaf` definitions to match `model.rs`.
2. **`gnmi_server/src/main.rs`** — set `ModelData.version` (in `supported_models`) to match the date of the newest `revision` in `gpu.yang`.
3. The actual served data (`model.rs` + `nvml.rs`/`faked.rs`/`sampled`) — must stay in sync with the `gpu.yang` definitions, since `gpu.yang` is the schema documentation/source-of-truth even though it isn't served at runtime (see Architecture above).

## Releasing / publishing the Docker image

The image is published to the Harbor project `harbor.infosim.net/research` (requires `docker login harbor.infosim.net`) and pulled from there for deployments (see `docker-compose.yaml` for Nvidia and `docker-compose.amd.yaml` for AMD-only hosts, which use `image:` rather than `build:`). It's one image for both vendors.

When cutting a new release:

1. Bump `version` in `gnmi_server/Cargo.toml`.
2. Run `./build-and-push.sh` — it reads the version from `gnmi_server/Cargo.toml`, builds, and pushes both `<version>` and `latest` tags to the registry.
3. Update the `image:` tag in `docker-compose.yaml` and `docker-compose.amd.yaml` to match the new version.

These three must never drift apart: the `ModelData.version` returned by `Capabilities` is a claim about which `gpu.yang` revision the live data tree conforms to.
