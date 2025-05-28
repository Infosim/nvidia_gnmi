use std::process::Command;

use csv::StringRecord;
use log::error;
use yang_model::{YangLeaf, YangList};

use crate::model::{Gpu, GpusOverview, Memory, PcieLink, Power};

use super::{NvidiaSmiResult, result::NvidiaSmiError};

fn nvidia_smi<T, F>(fields: &[&str], read: F) -> NvidiaSmiResult<Vec<T>>
where
  F: Fn(&StringRecord) -> NvidiaSmiResult<T>,
{
  let output = Command::new("nvidia-smi")
    .args(["--query-gpu", &fields.join(","), "--format", "csv,nounits"])
    .output()?;

  if !output.status.success() {
    // error!("");
    return Err(NvidiaSmiError::ProcessCode);
  }

  csv::Reader::from_reader(&*output.stdout)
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

fn get_rec_field(record: &StringRecord, index: usize) -> NvidiaSmiResult<&str> {
  record.get(index).ok_or(NvidiaSmiError::CsvFieldMissing(STATS_FIELDS[index])).map(|s| s.trim())
}

fn get_u8_rec_field(record: &StringRecord, index: usize) -> NvidiaSmiResult<u8> {
  let value = get_rec_field(record, index)?;

  value.parse().map_err(|err| {
    error!(err:err; "Couldn't parse field value {} as u8", value);
    NvidiaSmiError::ParseInt(err)
  })
}

fn get_u32_rec_field(record: &StringRecord, index: usize) -> NvidiaSmiResult<u32> {
  let value = get_rec_field(record, index)?;

  value.parse().map_err(|err| {
    error!(err:err; "Couldn't parse value {} for field {} as u32", value, STATS_FIELDS[index]);
    NvidiaSmiError::ParseInt(err)
  })
}

fn get_f64_rec_field(record: &StringRecord, index: usize) -> NvidiaSmiResult<f64> {
  let value = get_rec_field(record, index)?;

  value.parse().map_err(|err| {
    error!(err:err; "Couldn't parse value {} for field {} as f64", value, STATS_FIELDS[index]);
    NvidiaSmiError::ParseFloat(err)
  })
}

fn parse_memory(record: &StringRecord) -> NvidiaSmiResult<Memory> {
  Ok(Memory {
    total: get_u32_rec_field(record, 5)?.into(),
    used: get_u32_rec_field(record, 6)?.into(),
    reserved: get_u32_rec_field(record, 7)?.into(),
    free: get_u32_rec_field(record, 8)?.into(),
    utilization: get_u8_rec_field(record, 9)?.into(),
  })
}

fn parse_pcie_link(record: &StringRecord) -> NvidiaSmiResult<PcieLink> {
  Ok(PcieLink {
    current_gen: get_u8_rec_field(record, 13)?.into(),
    max_gen: get_u8_rec_field(record, 14)?.into(),
    current_width: get_u8_rec_field(record, 15)?.into(),
    max_width: get_u8_rec_field(record, 16)?.into(),
  })
}

fn parse_gpu_overview(record: &StringRecord) -> NvidiaSmiResult<Gpu> {
  Ok(Gpu {
    pci_bus_id: get_rec_field(record, 0)?.to_string().into(),
    name: get_rec_field(record, 1)?.to_string().into(),
    utilization: get_u8_rec_field(record, 2)?.into(),
    temperature: get_u8_rec_field(record, 3)?.into(),
    fan_speed: get_u8_rec_field(record, 4)?.into(),
    memory: parse_memory(record)?,
    power: Power {
      current_draw: get_f64_rec_field(record, 11)?.into(),
      limit: get_f64_rec_field(record, 12)?.into(),
    },
    pcie_link: parse_pcie_link(record)?,
  })
}

const DRIVER_VERSION_FIELDS: &[&str] = &["driver_version", "count"];

fn parse_driver_version_and_count(record: &StringRecord) -> NvidiaSmiResult<(String, u8)> {
  Ok((get_rec_field(record, 0)?.to_string(), get_u8_rec_field(record, 1)?))
}

pub fn get_gpus_overview() -> Result<GpusOverview, NvidiaSmiError> {
  let (driver_version, count) = nvidia_smi(DRIVER_VERSION_FIELDS, parse_driver_version_and_count)?
    .into_iter()
    .next()
    .ok_or(NvidiaSmiError::NoGPU)?;

  let gpus = nvidia_smi(STATS_FIELDS, parse_gpu_overview)?;

  Ok(GpusOverview {
    driver_version: YangLeaf(driver_version),
    count: YangLeaf(count),
    gpus: YangList { key_name: "pci_bus_id", child_name: "gpu", children: gpus },
  })
}
