mod error;

use csv::{Reader as CsvReader, StringRecord};
use std::process::Command;

use crate::model::{GPU, GPUsOverview, MemoryStats, PCIeLinkState, Power};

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

fn parse_memory(record: &StringRecord) -> NvidiaSmiResult<MemoryStats> {
  Ok(MemoryStats {
    total: get_rec_field(record, 5, "memory.total")?.parse()?,
    used: get_rec_field(record, 6, "memory.used")?.parse()?,
    reserved: get_rec_field(record, 6, "memory.used")?.parse()?,
    free: get_rec_field(record, 8, "memory.free")?.parse()?,
    utilization: get_rec_field(record, 9, "utilization.memory")?.parse()?,
    temperature: get_rec_field(record, 10, "temperature.memory")?.parse().ok(),
  })
}

fn parse_power(record: &StringRecord) -> NvidiaSmiResult<Power> {
  Ok(Power {
    current_draw: get_rec_field(record, 11, "power.draw")?.parse()?,
    limit: get_rec_field(record, 12, "power.limit")?.parse()?,
  })
}

fn parse_pcie_link(record: &StringRecord) -> NvidiaSmiResult<PCIeLinkState> {
  Ok(PCIeLinkState {
    current_gen: get_rec_field(record, 13, "pcie.link.gen.current")?.parse()?,
    max_gen: get_rec_field(record, 14, "pcie.link.gen.current")?.parse()?,
    current_width: get_rec_field(record, 15, "pcie.link.width.current")?.parse()?,
    max_width: get_rec_field(record, 16, "pcie.link.width.max")?.parse()?,
  })
}

fn parse_gpu_overview(record: &StringRecord) -> NvidiaSmiResult<GPU> {
  Ok(GPU {
    pci_bus_id: get_rec_field(record, 0, "pci.bus")?.to_string(),
    name: get_rec_field(record, 1, "name")?.to_string(),
    utilization: get_rec_field(record, 2, "utilization.gpu")?.parse()?,
    temperature: get_rec_field(record, 3, "temperature.gpu")?.parse()?,
    fan_speed: get_rec_field(record, 4, "fan.speed")?.parse()?,
    memory: parse_memory(&record)?,
    power: parse_power(&record)?,
    pci_link: parse_pcie_link(&record)?,
  })
}

const DRIVER_VERSION_FIELDS: &[&str] = &["driver_version", "count"];

fn parse_driver_version_and_count(record: &StringRecord) -> NvidiaSmiResult<(String, u8)> {
  Ok((
    get_rec_field(record, 0, "driver_version")?.to_string(),
    get_rec_field(record, 1, "count")?.parse::<u8>()?,
  ))
}

pub fn get_gpus_overview() -> Result<GPUsOverview, NvidiaSmiError> {
  let (driver_version, count) = nvidia_smi(DRIVER_VERSION_FIELDS, parse_driver_version_and_count)?
    .into_iter()
    .nth(0)
    .ok_or(NvidiaSmiError::NoGPU)?;

  let gpus = nvidia_smi(STATS_FIELDS, parse_gpu_overview)?;

  Ok(GPUsOverview {
    driver_version,
    count,
    gpus,
  })
}
