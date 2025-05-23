mod error;

use csv::{Reader as CsvReader, StringRecord};
use std::process::Command;

use crate::yang::{YangContainer, YangLeaf, YangList};

use self::error::NvidiaSmiError;

pub type NvidiaSmiResult<T> = Result<T, NvidiaSmiError>;

fn nvidia_smi<T, F>(fields: &[&str], read: F) -> NvidiaSmiResult<Vec<T>>
where
  F: Fn(&StringRecord) -> NvidiaSmiResult<T>,
{
  let output = Command::new("nvidia-smi")
    .args(["--query-gpu", &fields.join(","), "--format", "csv,nounits"])
    .output()?;

  if !output.status.success() {
    return Err(NvidiaSmiError::ProcessCode);
  }

  CsvReader::from_reader(&*output.stdout)
    .records()
    .collect::<Result<Vec<_>, _>>()?
    .iter()
    .map(read)
    .collect::<Result<Vec<_>, _>>()
}

const STATS_FIELDS: &[&str] = &[
  // 0
  "pci.bus",
  "name",
  "utilization.gpu",
  "temperature.gpu",
  "fan.speed",
  // 5
  "memory.total",
  "memory.used",
  "memory.reserved",
  "memory.free",
  "utilization.memory",
  // 10
  "temperature.memory",
  "power.draw",
  "power.limit",
  "pcie.link.gen.current",
  "pcie.link.gen.max",
  // 15
  "pcie.link.width.current",
  "pcie.link.width.max",
];

fn get_rec_field<'a>(record: &'a StringRecord, index: usize, name: &'static str) -> NvidiaSmiResult<&'a str> {
  record
    .get(index)
    .ok_or(NvidiaSmiError::CsvFieldMissing(name))
    .map(|s| s.trim())
}

fn parse_memory(record: &StringRecord) -> NvidiaSmiResult<YangContainer> {
  Ok(YangContainer::from([
    (
      "total",
      YangLeaf::uint32_box(get_rec_field(record, 5, "memory.total")?.parse()?),
    ),
    (
      "used",
      YangLeaf::uint32_box(get_rec_field(record, 6, "memory.used")?.parse()?),
    ),
    (
      "reserved",
      YangLeaf::uint32_box(get_rec_field(record, 6, "memory.used")?.parse()?),
    ),
    (
      "free",
      YangLeaf::uint32_box(get_rec_field(record, 8, "memory.free")?.parse()?),
    ),
    (
      "utilization",
      YangLeaf::uint32_box(get_rec_field(record, 9, "utilization.memory")?.parse()?),
    ), /*(
         "temperature",
         get_rec_field(record, 10, "temperature.memory")?.parse().ok(),
       ),*/
  ]))
}

fn parse_power(record: &StringRecord) -> NvidiaSmiResult<YangContainer> {
  Ok(YangContainer::from([
    (
      "current_draw",
      YangLeaf::double64_box(get_rec_field(record, 11, "power.draw")?.parse::<f64>()?),
    ),
    (
      "limit",
      YangLeaf::double64_box(get_rec_field(record, 12, "power.limit")?.parse::<f64>()?),
    ),
  ]))
}

fn parse_pcie_link(record: &StringRecord) -> NvidiaSmiResult<YangContainer> {
  Ok(YangContainer::from([
    (
      "current_gen",
      YangLeaf::uint8_box(get_rec_field(record, 13, "pcie.link.gen.current")?.parse()?),
    ),
    (
      "max_gen",
      YangLeaf::uint8_box(get_rec_field(record, 14, "pcie.link.gen.current")?.parse()?),
    ),
    (
      "current_width",
      YangLeaf::uint8_box(get_rec_field(record, 15, "pcie.link.width.current")?.parse()?),
    ),
    (
      "max_width",
      YangLeaf::uint8_box(get_rec_field(record, 16, "pcie.link.width.max")?.parse()?),
    ),
  ]))
}

fn parse_gpu_overview(record: &StringRecord) -> NvidiaSmiResult<YangContainer> {
  Ok(YangContainer::from([
    ("pci_bus_id", YangLeaf::str_box(get_rec_field(record, 0, "pci.bus")?)),
    ("name", YangLeaf::str_box(get_rec_field(record, 1, "name")?)),
    (
      "utilization",
      YangLeaf::uint8_box(get_rec_field(record, 2, "utilization.gpu")?.parse()?),
    ),
    (
      "temperature",
      YangLeaf::uint8_box(get_rec_field(record, 3, "temperature.gpu")?.parse()?),
    ),
    (
      "fan_speed",
      YangLeaf::uint8_box(get_rec_field(record, 4, "fan.speed")?.parse()?),
    ),
    ("memory", Box::new(parse_memory(record)?)),
    ("power", Box::new(parse_power(record)?)),
    ("pci_link", Box::new(parse_pcie_link(record)?)),
  ]))
}

const DRIVER_VERSION_FIELDS: &[&str] = &["driver_version", "count"];

fn parse_driver_version_and_count(record: &StringRecord) -> NvidiaSmiResult<(String, u8)> {
  Ok((
    get_rec_field(record, 0, "driver_version")?.to_string(),
    get_rec_field(record, 1, "count")?.parse::<u8>()?,
  ))
}

pub fn get_gpus_overview() -> Result<YangContainer, NvidiaSmiError> {
  let (driver_version, count) = nvidia_smi(DRIVER_VERSION_FIELDS, parse_driver_version_and_count)?
    .into_iter()
    .next()
    .ok_or(NvidiaSmiError::NoGPU)?;

  let gpus = nvidia_smi(STATS_FIELDS, parse_gpu_overview)?;

  Ok(YangContainer::from([
    ("driver-version", Box::new(YangLeaf::String(driver_version))),
    ("count", YangLeaf::uint8_box(count)),
    (
      "gpus",
      Box::new(YangList {
        key_name: "pci_bus_id",
        child_name: "gpu",
        children: gpus,
      }),
    ),
  ]))
}
