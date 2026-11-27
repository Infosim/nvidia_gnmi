# Integration into StableNet

This guide assumes that

* the gNMI server is already running on a GPU server (see the [main README](../README.md)) with ip `<ip>` on port `57400`
  (or the `GNMI_PORT` configured there) and you know the `<username>` and `<password>` (if credentials are configured)
* the StableNet Agent and Server are installed in version 27 or greater
* the StableNet Telemetry Module is deployed and active on the agent that should collect the GPU data
  (the module must be active *before* the discovery runs, see below)

The integration consists of two templates:

* the telemetry template [telemetry_template.json](./telemetry_template.json), which defines how the gNMI data is
  collected and mapped to measurement values, including names, units, and monitors
* the discovery template [GPU Discovery.xml](./GPU%20Discovery.xml), which adds the GPU server to StableNet and
  creates one telemetry measurement per GPU

No external template is needed in StableNet 27.

## Import the telemetry template

Import [telemetry_template.json](./telemetry_template.json) as a Telemetry Template via the Portal under
`Management` / `Templates`.

Key details:
- The gNMI subscription path is `/gpus/gpu[pci_address=*]`, which subscribes to each GPU individually
  (one Telegraf metric per GPU, keyed by `pci_address`).
- `keyDevice` is the Telegraf `source` tag (the IP of the GPU server), `keyX` is the `pci_address`. Together they
  match the measurements created by the discovery template.
- All 10 dynamic GPU metrics are mapped (utilization, temperature, fan speed, memory used/free/reserved/utilization,
  power draw, PCIe gen, PCIe width). Total memory, power limit, and the maximum PCIe gen/width are constants for a
  particular GPU model and therefore not mapped.
- Every measurement is tagged with `Measurement Category 0` = `GPU`.

The template includes monitors with alarm thresholds for:
- **GPU Utilization** — alarm above 95% (Major)
- **Temperature** — alarm above 85°C (Major)
- **Memory Utilization** — alarm above 90% (Minor)
- **Power Draw** — alarm above 120W (Minor), suited to an RTX 4000 Ada (130W limit); adjust it to your cards' power limit

## Retrieve PCI addresses

Before creating the discovery template you need to know the PCI address of every GPU in the server.
Query them via gNMI:

```bash
# use --insecure if you haven't configured a certificate, omit -u/-p if no credentials are configured
gnmic -a <ip>:57400 -u <username> -p <password> --insecure get --path /gpus
```

The response will contain a JSON object with the GPU list. Look for the `pci_address` field of each GPU:

```json
{
  "gpus": [
    { "pci_address": "0000:01:00.0", "name": "NVIDIA RTX 4000 Ada Generation", ... },
    { "pci_address": "0000:c1:00.0", "name": "NVIDIA RTX 4000 Ada Generation", ... },
    { "pci_address": "0000:e1:00.0", "name": "NVIDIA RTX 4000 Ada Generation", ... }
  ]
}
```

You will need one `<telemetry>` element per `pci_address` in the discovery template below.

## Create the discovery template

A ready-made example can be found in [GPU Discovery.xml](./GPU%20Discovery.xml) — it discovers a server
with the 3 GPUs from the example output above.

Adjust the `<device>` block (replace the `<ip>`, `<username>`, and `<password>` placeholders) and the `<telemetry>` elements
to match the PCI addresses from your gNMI query:

* The `ip` attribute identifies the GPU server.
* The `telemetryuser`, `telemetrypassword`, `telemetryport`, `telemetrysecurity`, and `telemetryproperties`
  attributes configure the gNMI connection.
    * `telemetryport` must match the port the gNMI server is published on (default `57400`).
    * `telemetrysecurity="plain"` documents that the gNMI server runs without TLS (StableNet defaults to TLS). The
      Telemetry Module itself ignores this attribute; TLS is configured via `telemetryproperties` (see [TLS](#tls)).
    * `telemetryproperties="encoding=json"` selects the gNMI encoding the server supports.
    * If the gNMI server runs without credentials, leave out `telemetryuser` and `telemetrypassword`.
* `auto="false"` prevents auto-creation of SNMP/ping measurements (the GPU server usually isn't a
  regular SNMP device).
* `<discoverymodules>` with `<module modulekey="telemetry"/>` is required: it makes the discovery register the
  device with the Telemetry Module. Without it, the measurements are created but never receive data.
* Each `<telemetry>` element creates one telemetry measurement.
    * `name` must match the telemetry template (`GPU gNMI Monitoring`).
    * `keydevice` + `keyx` identify the measurement: the device IP and the PCI address. The `keyx` value must match
      the `pci_address` reported by the gNMI server.
    * `keyy=""` and `keyz=""` must be set explicitly. Without them StableNet stores the literal text `null` in the
      measurement key, which doesn't match the (empty) keys the Telemetry Module sends, so no data arrives.
    * `entryname` must be unique per GPU (we use the PCI address). It is appended to the measurement name; without
      it all elements produce the same measurement name and overwrite each other, leaving only one measurement.

Import the file as a Discovery Template via the Portal under `Management` / `Templates`.

## Create and run the Discovery Job

To execute a discovery template you need to create and run a Discovery Job.
You can do this in the Device Automation view in the Portal found under `Operation` / `Device Automation`.

* Use the button `Create`, go to the `Discovery` submenu and select `Discovery Job` to create a new Job.
* You need to give it a name in the `Naming` tab, for example "GPU Server & Measurements Discovery".
* Set the `Schedule Settings` to "Single" since we - usually - only want to run this Job once.
* Select the Template `GPU Telemetry Measurements` (see above) in the `Discovery Template` tab.
* You don't need to do anything in the other tabs.
* Click `Create` to create the Job.

There should be a new Discovery Job now with `Interval Type` `Single` that hasn't yet been run (the column
`Last Execution` contains `never`).
Use the option `Start Job` in the context menu and confirm with `Start` to run the job.

Once the Job has run the GPU server is imported into StableNet with one measurement per GPU, and the Telemetry
Module starts collecting the data. If the Telemetry Module wasn't active during the discovery, activate it and run
the Discovery Job again.

The first values should show up in the measurements after a minute or two.

After each run of the Discovery Job, the Telemetry Module may subscribe to the paths of other `Generic` telemetry
templates (e.g. Openconfig) for a few minutes until its configuration is updated. The gNMI server rejects them; this
is harmless and only shows up as errors in the logs.

## TLS

If the gNMI server runs with TLS (see the [main README](../README.md#tls)), configure the connection via
`telemetryproperties`. The Telemetry Module ignores `telemetrysecurity`, so set the Telegraf TLS options directly:

```xml
<device ip="<ip>" auto="false" discover="true"
    telemetryuser="<username>" telemetrypassword="<password>"
    telemetryport="57400" telemetrysecurity="secure"
    telemetryproperties="encoding=json,tls_enable=true,tls_ca=/etc/ssl/certs/ca-certificates.crt,tls_server_name=<dns-name>">
```

* `tls_enable=true` enables TLS.
* `tls_ca` is required for certificate verification, even if the certificate is issued by a publicly trusted CA.
  It is a path on the StableNet Agent; the system CA bundle (e.g. `/etc/ssl/certs/ca-certificates.crt`) works for
  publicly trusted certificates, otherwise use the file of your own CA.
* `tls_server_name` is the DNS name in the server certificate. It is needed because the agent connects to the device
  IP, which usually isn't contained in the certificate.
* For a self-signed certificate, use `tls_enable=true,insecure_skip_verify=true` instead of `tls_ca` and
  `tls_server_name` (no verification; not tested).
