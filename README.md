# GNMI Server for Nvidia GPUs

This repository contains the code for a gnmi server that exposes Nvidia gpu telemetry.
The project is build with Rust, so you need a working Rust toolchain (preferably `stable`) installed.
It's best to use [rustup](https://rustup.rs/).

For a production build it's advised to use [`cross`](https://github.com/cross-rs/cross) to build the project to improve compatibility with different Distros or Windows versions.

## Setup

```bash
# clone the repository
git clone https://github.com/Infosim/nvidia_gnmi.git
cd nvidia_smi

# build the project in dev mode (optional)
cargo build

# run the project in dev mode
cargo run

# build locally in release mode
cargo build --release

# build with cross for improved compatibility
cross build --target x856_64-unknown-linux-gnu --release
```

## Integration into StableNet

See [StableNet Deployment](./stablenet_deployment/README.md)
