use nvml_wrapper::{
  Nvml,
  enum_wrappers::device::TemperatureSensor,
  struct_wrappers::device::{MemoryInfo, Utilization},
};
use yang_model::YangList;

use crate::gpus_overview::result::GpuError;
use crate::model::{Gpu, GpusOverview, Memory, PcieLink, Power};

pub fn get_gpus_overview(nvml: &Nvml) -> Result<GpusOverview, GpuError> {
  let driver_version = nvml.sys_driver_version()?;
  let device_count = nvml.device_count()?;

  let gpus = (0..device_count)
    .map(|i| {
      let device = nvml.device_by_index(i)?;

      let MemoryInfo { total, used, free, reserved, .. } = device.memory_info()?;
      let Utilization { gpu: gpu_util, memory: memory_util } = device.utilization_rates()?;

      Ok(Gpu {
        pci_bus_id: format!("0x{:x}", device.pci_info()?.bus).into(),
        name: device.name()?.into(),
        utilization: (gpu_util as u8).into(),
        temperature: (device.temperature(TemperatureSensor::Gpu)? as u8).into(),
        fan_speed: (device.fan_speed(0).unwrap_or(0) as u8).into(),
        memory: Memory {
          total: ((total / 1_048_576) as u32).into(),
          used: ((used / 1_048_576) as u32).into(),
          reserved: ((reserved / 1_048_576) as u32).into(),
          free: ((free / 1_048_576) as u32).into(),
          utilization: (memory_util as u8).into(),
        },
        power: Power {
          current_draw: (device.power_usage()? as f64 / 1_000.0).into(),
          limit: (device.power_management_limit()? as f64 / 1_000.0).into(),
        },
        pcie_link: PcieLink {
          current_gen: (device.current_pcie_link_gen()? as u8).into(),
          max_gen: (device.max_pcie_link_gen()? as u8).into(),
          current_width: (device.current_pcie_link_width()? as u8).into(),
          max_width: (device.max_pcie_link_width()? as u8).into(),
        },
      })
    })
    .collect::<Result<Vec<_>, GpuError>>()?;

  Ok(GpusOverview {
    driver_version: driver_version.into(),
    count: (device_count as u8).into(),
    gpus: YangList { key_name: "pci_bus_id", child_name: "gpu", children: gpus },
  })
}
