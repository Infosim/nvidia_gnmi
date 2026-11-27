# gNMI Server for GPUs

A small server that reads GPU telemetry (utilization, temperature, fan speed, memory, power, PCIe link)
from **Nvidia** GPUs (via NVML) and **AMD** GPUs (via the Linux `amdgpu` driver's sysfs files) and
serves it via [gNMI](https://github.com/openconfig/reference/blob/master/rpc/gnmi/gnmi-specification.md).
StableNet's Telemetry Module subscribes to it to create GPU measurements and alarms.

The data model is described in [`gpu.yang`](./gpu.yang).

## Deployment with Docker (recommended)

The server is shipped as a Docker image in Harbor: `harbor.infosim.net/research/gpu_gnmi_server`.
The same image works for Nvidia and AMD GPUs; only the compose file differs. A deployment needs nothing
but the compose file and a `.env` file, no checkout of this repository.

| GPU vendor | Compose file |
|------------|--------------|
| Nvidia (or mixed Nvidia + AMD) | [`docker-compose.yaml`](./docker-compose.yaml) |
| AMD only | [`docker-compose.amd.yaml`](./docker-compose.amd.yaml) |

### Prerequisites

- Linux host with the GPU driver installed and working (Nvidia: `nvidia-smi` shows the GPUs;
  AMD: the `amdgpu` kernel driver is loaded).
- Docker with the Compose plugin (`docker compose version`).
- **Nvidia only:** the [NVIDIA Container Toolkit](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/latest/install-guide.html),
  so that containers can access the GPUs. Check it with
  `docker run --rm --gpus all debian:trixie-slim nvidia-smi`.
- A Harbor account with access to the `research` project.
- The gNMI port (default `57400`) must be reachable from the StableNet agent that collects the telemetry.

### Installation

1. Create a directory and download the compose file for your GPU vendor as `docker-compose.yaml`:

   ```bash
   mkdir gpu-gnmi && cd gpu-gnmi

   # Nvidia
   curl -fsSL -o docker-compose.yaml https://raw.githubusercontent.com/Infosim/nvidia_gnmi/main/docker-compose.yaml

   # AMD only
   curl -fsSL -o docker-compose.yaml https://raw.githubusercontent.com/Infosim/nvidia_gnmi/main/docker-compose.amd.yaml
   ```

2. Create a file `.env` in the same directory with the credentials that gNMI clients
   (e.g. StableNet) must use:

   ```bash
   GNMI_USERNAME=<username>
   GNMI_PASSWORD=<password>
   # optional: use another port than 57400 on the host, e.g. if 57400 is already in use
   # GNMI_PORT=57401
   # optional: enable TLS, see below
   # GNMI_TLS_FOLDER=/tls
   ```

   The whole configuration lives in `.env`; `docker-compose.yaml` only needs to be edited for TLS.

3. Log in to Harbor (only needed once per host) and start the server:

   ```bash
   docker login harbor.infosim.net
   docker compose pull
   docker compose up -d
   ```

### Check that it works

```bash
docker compose ps        # the container should be "running"
docker compose logs      # should not contain errors
```

If [`gnmic`](https://gnmic.openconfig.net/) is installed, query the GPUs (from the GPU server or the
StableNet agent):

```bash
gnmic -a <ip>:57400 -u <username> -p <password> --insecure get --path /
```

The answer lists every GPU with its `pci_address` – you'll need these addresses for the
[StableNet integration](./stablenet_deployment/README.md).

Typical log messages:

- `NVML not available, Nvidia GPUs are not monitored` – expected on AMD-only hosts. On an Nvidia host it
  means the container can't access the Nvidia driver (check the NVIDIA Container Toolkit).
- `No supported GPU found` (container stops) – no Nvidia or AMD GPU is visible.

### Options

- **Port:** set `GNMI_PORT` in `.env` to publish the server on another host port. StableNet must then use
  the same port (`telemetryport` in the discovery template).
- **TLS:** see [TLS](#tls) below.
- **Without authentication:** leave `GNMI_USERNAME` and `GNMI_PASSWORD` out of `.env`. Every request is
  accepted and a warning is logged at startup. Only use this in closed networks. (Setting them to an
  empty value is an error and stops the server.)

### TLS

Without TLS, gNMI traffic (including the credentials) is sent unencrypted. To enable TLS, put two PEM
files into a directory `tls` next to `docker-compose.yaml`:

| File | Content |
|------|---------|
| `tls/server.pem` | The server certificate, followed by any intermediate CA certificates (full chain). The certificate's subject alternative names must contain the IP address or DNS name that clients connect to. |
| `tls/server.key` | The certificate's private key, **unencrypted** (RSA or EC). |

Where the certificate comes from:

- **Certificate from your CA (recommended):** request a server certificate for the GPU server's DNS name
  and/or IP address from your organization's CA and store certificate chain and key as above.
- **Self-signed (for tests):** download and run [`generate_tls.sh`](./generate_tls.sh) (needs `openssl`).
  It creates `tls/server.pem` and `tls/server.key`, valid for one year. Clients have to skip certificate
  verification.

Then uncomment the `volumes` lines in `docker-compose.yaml`, add `GNMI_TLS_FOLDER=/tls` to `.env` and run
`docker compose up -d`. Check it with `gnmic`:

```bash
# certificate from your CA (--tls-ca is only needed if the CA isn't trusted system-wide)
gnmic -a <ip>:57400 -u <username> -p <password> --tls-ca <ca.pem> get --path /count

# self-signed certificate
gnmic -a <ip>:57400 -u <username> -p <password> --skip-verify get --path /count
```

StableNet must then connect with TLS as well (`telemetrysecurity` on the device in the discovery template, see the
[StableNet integration](./stablenet_deployment/README.md); not tested yet).

### Updating

Set the new version in the `image:` line of `docker-compose.yaml` (or download the file again if you
haven't changed it), then:

```bash
docker compose pull
docker compose up -d
```

To roll back, set the previous version in `image:` and run the same commands. Available versions are
listed in Harbor.

## Server options

Every option can be given on the command line or as an environment variable (the compose files pass the
environment variables from `.env` into the container):

| Option | Environment variable | Description |
|--------|----------------------|-------------|
| `-u`, `--username` | `GNMI_USERNAME` | Username that clients must send. Optional, but must be given together with the password. |
| `-p`, `--password` | `GNMI_PASSWORD` | Password that clients must send. Optional, but must be given together with the username. |
| `-t`, `--tls-files-folder` | `GNMI_TLS_FOLDER` | Folder containing `server.pem`/`server.key`. Without it, the server runs without TLS. |
| `-P`, `--port` | – | Port to listen on. Default: `57400` (the standard gNMI port). |
| – | `RUST_LOG` | Log level (the compose files use `warn`). |

`GNMI_PORT` in `.env` is not a server option: it's only used by Docker Compose to choose the port on
the host. Inside the container, the server always listens on `57400`.

## Integration into StableNet

See [StableNet Deployment](./stablenet_deployment/README.md).

## Telegraf integration

The telemetry can also be collected with Telegraf's
[`inputs.gnmi`](https://github.com/influxdata/telegraf/tree/master/plugins/inputs/gnmi) plugin.
See `telegraf.conf` for an example that subscribes to `/gpus/gpu[pci_address=*]` and writes the results
to a JSON file.

## Development

The server is written in Rust; install a `stable` toolchain via [rustup](https://rustup.rs/).
Building requires `protoc` (package `protobuf-compiler`).

```bash
# build and run (needs an Nvidia and/or AMD GPU)
cargo run -- -u <username> -p <password>

# run with fake GPU data, no GPU needed
cargo run --features fake -- -u <username> -p <password>

# AMD-only build without NVML support
cargo build --release --no-default-features

# lint; format with nightly, since rustfmt.toml uses nightly-only options
cargo clippy
cargo +nightly fmt
```

For a release binary outside Docker, [`cross`](https://github.com/cross-rs/cross) improves compatibility
with different Linux distributions:

```bash
cross build --target x86_64-unknown-linux-gnu --release
```

### Releasing a new Docker image

1. Bump `version` in `gnmi_server/Cargo.toml`.
2. Run `./build-and-push.sh` (needs `docker login harbor.infosim.net`). It builds the image and pushes
   `<version>` and `latest` to `harbor.infosim.net/research/gpu_gnmi_server`.
3. Update the `image:` tag in both compose files.

If the data model changes, `gpu.yang` needs a new revision as well (see `CLAUDE.md`).
