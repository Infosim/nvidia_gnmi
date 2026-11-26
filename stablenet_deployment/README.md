# Integration into StableNet

This guide assumes that

* the gNMI server is already running on a GPU server (see the [main README](../README.md)) with ip `<ip>` on port `57400`
  (or the `GNMI_PORT` configured there) and you know the `<username>` and `<password>`
* the StableNet Agent and Server are installed in the default locations (`/opt/stablenet/...`)
* the StableNet Telemetry Module is installed in version 26 or greater

## Create the external template

The external template defines the names, units, and monitors for the values in a measurement.

A ready-made file can be found in the file [GPU Telemetry External.xml](./GPU%20Telemetry%20External.xml).
The outputs that are commented out are included in the GNMI output, but are constants (for a particular GPU model).
They are only included for completeness.

The template includes monitors with alarm thresholds for:
- **GPU Utilization** — alarm above 95% (Major)
- **Temperature** — alarm above 85°C (Major)
- **Memory Utilization** — alarm above 90% (Minor)
- **Power Draw** — alarm above 300W (Minor)

This file needs to be imported as an "External Template" into StableNet via the Template Manager
(found in the Portal under `Management` / `Templates`).

## Retrieve PCI addresses

Before creating the discovery template you need to know the PCI address of every GPU in the server.
Query them via gNMI:

```bash
# use --insecure if you haven't configured a certificate
gnmic -a <ip>:57400 -u <username> -p <password> --insecure get --path /gpus
```

The response will contain a JSON object with the GPU list. Look for the `pci_address` field of each GPU:

```json
{
  "gpus": [
    { "pci_address": "0000:21:00.0", "name": "NVIDIA RTX 4000 Ada Generation", ... },
    { "pci_address": "0000:22:00.0", "name": "NVIDIA RTX 4000 Ada Generation", ... },
    { "pci_address": "0000:c1:00.0", "name": "NVIDIA GeForce RTX 4090", ... },
    { "pci_address": "0000:c2:00.0", "name": "NVIDIA GeForce RTX 4090", ... }
  ]
}
```

You will need one `<external>` element per `pci_address` in the discovery template below.

## Create discovery template

The discovery template imports the GPU server into StableNet and creates one External Measurement per GPU.
A ready-made example can be found in [GPU Discovery.xml](./GPU%20Discovery.xml) — it discovers a server
at `10.1.20.60` with the 4 GPUs from the example output above.

Adjust the `<device>` block and `<external>` elements to match the PCI addresses from your gNMI query:

* The `ip` attribute identifies the GPU server.
* The `telemetryuser`, `telemetrypassword`, `telemetryport`, and `telemetryoptions` attributes configure
  the gNMI connection (no separate device JSON file is needed in StableNet 26).
  `telemetryport` must match the port the gNMI server is published on (default `57400`).
* `auto="false"` prevents auto-creation of SNMP/ping measurements (the GPU server usually isn't a
  regular SNMP device).
* Each `<external>` element creates one External Measurement.
    * `name` must match the External Template (`GPU Telemetry External`).
    * `keydevice` + `keyx` must be unique — we use the device reference and the PCI address.
    * The `keyx` value must match the `pci_address` reported by the gNMI server.

## Create and run the Discovery Job

To execute a discovery template you need to create and run a Discovery Job.
You can do this in the Device Automation view in the Portal found under `Operation` / `Device Automation`.

* Use the button `Create`, go to the `Discovery` submenu and select `Discovery Job` to create a new Job.
* You need to give it a name in the `Naming` tab, for example "GPU Server & Measurements Discovery".
* Set the `Schedule Settings` to "Single" since we - usually - only want to run this Job once.
* Select the Template `GPU External Measurements` (see above) in the `Discovery Template` tab.
* You don't need to do anything in the other tabs.
* Click `Create` to create the Job.

There should be a new Discovery Job now with `Interval Type` `Single` that hasn't yet been run (the column
`Last Execution` contains `never`).
Use the option `Start Job` in the context menu and confirm with `Start` to run the job.

Once the Job has run the GPU servers should be imported into StableNet and the measurements created.
The telemetry credentials are stored on the device directly (via the `telemetryuser`, `telemetrypassword`,
`telemetryport`, and `telemetryoptions` attributes on `<device>`), so no separate device JSON file is needed.

It's advised to (re)deploy the telemetry module (via the Portal or Rich Client) after discovery.
When the agent has rebooted it starts to subscribe to the gnmi service.

## Create the telemetry template

The telemetry template maps the gNMI data to the external template outputs.
A ready-made template can be found in [telemetry_template.json](./telemetry_template.json).

Key details:
- The gNMI subscription path is `/gpus/gpu[pci_address=*]`, which subscribes to each GPU individually
  (one Telegraf metric per GPU, keyed by `pci_address`).
- The `element-key` is `$['fields']['pci_address']`, matching the list key from the gNMI response.
- The `key-x` in the measurement section uses the `pci_address` to match the external measurement
  created during discovery.
- All 10 dynamic GPU metrics are mapped (utilization, temperature, fan speed, memory used/free/reserved/utilization,
  power draw, PCIe gen, PCIe width).

Import this template via the Portal under `Management` / `Templates` (Telemetry Templates)
or via the Rich Client under `Fault & Performance` / `Telemetry Templates`.
