# Integration into StableNet

This guide assumes that

* the GNMI service is already running on a gpu server with ip `<ip>` on port `57400` and you know the `<username>` and
  `<password>`
* the StableNet Agent and Server are installed in the default locations (`/opt/stablenet/...`)
* the StableNet Telemetry Module is installed in version 25.0.2 or greater

## Create the external template

The external template defines the names and units for the values in a measurement.

A ready-made file can be found in the file [GPU Telemetry External.xml](./GPU%20Telemetry%20External.xml).
The outputs that are commented out are included in the GNMI output, but are constants (for a particular GPU model).
They are only included for completeness.

This file needs to be imported as an "External Template" into StableNet via the Template Manager
(found in the Portal under `Management` / `Templates`).

## Create discovery template

The discovery file is needed to import a device into StableNet.
It can also create the External Measurements needed so StableNet can allocate the incoming data to a specific device.

Below you can find a basic version of such a "Discovery template".
To get the data needed to fill this template you can run a simple GNMI get on your GPU server and note the values for
the field `pci_bus_id`.

```bash
# use insecure if you haven't configured a certificate
`gnmic -a <ip> -u <username> -p <password> --insecure get --path /gpus
```

* A `<device />` block defines a single gpu server and is found by its IP which needs to be inserted into the `ip`
  attribute.
* There needs to be a `<external />` element __for every single GPU__ in this device to create a measurement for it.
    * The `name` attribute defines the External Template (see above) to use for the incoming data, so it needs to be
      `GPU Telemetry External`.
    * The combination of the (optional) attributes `keydevice`, `keyx`, `keyy` and `keyz` identify this measurement and
      therefore __must__ be unique.
      Since GPUs on different servers can sit on the same PCI Bus ID, we use a combination of the Device Name and the
      PCI Bus ID as identifier.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<discover lifecycle="production" xmlns="http://www.infosim.net/template"
    xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
    xsi:schemaLocation="http://www.infosim.net/template http://xml.infosim.net/schema/autoconf.xsd">
  <name>GPU External Measurements</name>
  <version>1</version>

  <!-- discover device with this ip -->
  <device ip="<ip>">
    <!-- create external measurement for gpu on PCI Bus with ID <pci_bus_id> -->
    <external name="GPU Telemetry External" keydevice="$REF:device:resolved" keyx="<pci_bus_id>"></external>
  </device>
</discover>
```

## Create and run the Discovery Job

To execute a discovery template you need to create and run a Discovery Job.
You can do this in the Jobs view in the Portal found under `Operation` / `Automation`.

* Use the button `Create`, go to the `Discovery` submenu and select `Discovery Job` to create a new Job.
* You need to give it a name in the `General Options` tab, for example "GPU Server & Measurements Discovery".
* Set the `Time Settings` to "Single" in the `Schedule Settings` since we - usually - only want to run this Job once.
* Select the Template `GPU External Measurements` (see above) in the `Discovery Template` tab.
* You don't need to do anything in the other tabs.
* Click `Create` to create the Job.

There should be a new Discovery Job now with `Interval Type` `Single` that hasn't yet been run (the column
`Last Execution` contains `never`).
Use the option `Start` in the context menu and confirm with `Start` to run the job.
You can watch the progress in the Job Analyzer (with `Analysis` and `Jump to Job Analyzer` in the context menu).

Once the Job has run the GPU servers should be imported into StableNet and the measurements created.
There is no incoming data for the external measurements yet.

## Create `device-<ip>.json` file

To access the gnmi service on the gpu server the StableNet Agent needs certain information.
This information is given in a file for this specific device named `device-<ip>.json`.
The file must be placed in `/opt/stablenet/snagent/modulecontroller/modules/telemetry-<version>/devices/`.
You need to remove all comments.

```json5
{
  // gnmi service ip and port
  "ip":           "<ip>",
  "port":         57400,
  // Dummy implementation of gnmi without idiosyncrasies
  "vendor":       "Nokia",
  "os":           { "name": "Test OS", "version": "1.1.1" },
  // credentials for gnmi access
  "credentials":  {
    "username": "<gnmi_username>",
    "password": "<gnmi_password>"
  },
  // gnmi server is supposed to send json back
  "properties":   [
    { "key": "encoding", "value": "json" }
  ],
  // name of external template -> contains monitor definitions
  "measurements": [ "<external_template_name>" ]
}
```

It's advised to (re)deploy the telemetry module (via the RichClient) to reload the device files.
When the agent has rebooted it starts to subscribe to the gnmi service.

## Create the telemetry template

```json5
{
  // standard
  "name":              "GPU Monitoring Telemetry",
  "version":           1,
  "lifecycle":         "testing",
  "description":       "",
  // use telegraf
  "type":              "telegraf",
  // name of the external template
  "target":            "<external_template_name>",
  // TODO: why repeat vendor / os from device-<ip>.json, why is os an array?
  "vendor":            "Nokia",
  "os":                [
    { "name": "Test OS", "exact_version": "1.1.1" }
  ],
  //
  "sources":           [
    {
      "name":        "nvidia-gnmi",
      "element-key": "",
      "properties":  [
        // gnmi -> path and origin
        { "key": "origin", "value": "" },
        { "key": "path", "value": "/gpus" }
      ]
    }
  ],
  // TODO: Don't change this! why? -> goes to telegraf?
  "vendor-properties": [
    { "key": "measurement_interval", "value": "30 sec" }
  ],
  // defines mapping of telegraf output to external measurements for StableNet
  "measurement":       {
    // the key-X fields define how to find the *unique* corresponding measurement, not all have to be used
    "key-device":       "",
    "key-x":            "GpuMonitoring",
    "key-y":            "Test",
    "key-z":            "$['fields']['pci_bus_id']",
    // TODO: can be left empty, why use them?
    "measurement-name": "",
    "group":            "Telemetry|GPU",
    // Query: where to search for field in telegraf output, map to id
    "queries":          [
      { "id": "util", "query": "$['fields']['utilization']" },
      { "id": "temp", "query": "$['fields']['temperature']" }
    ],
    // use id from queries to map value to field in external template
    "outputs":          [
      { "id": 1, "type": "absolute", "value": "util" },
      { "id": 8, "type": "absolute", "value": "temp" }
    ]
  }
}
```

### Questions:

* how does the telegraf adapter handle *multiple* outputs?
