use nvml_wrapper::{
  Nvml,
  enum_wrappers::device::TemperatureSensor,
  struct_wrappers::device::{MemoryInfo, Utilization},
};
use yang_model::YangList;

use crate::gpus_overview::{BYTES_PER_MIB, result::GpuError};

const MILLIWATTS_PER_WATT: u32 = 1_000;

use crate::model::{Generation, Gpu, GpusOverview, Memory, PciLocation, PcieLink, Power, Width};

pub fn get_gpus_overview(nvml: &Nvml) -> Result<GpusOverview, GpuError> {
  let driver_version = nvml.sys_driver_version()?;
  let device_count = nvml.device_count()?;

  let gpus = (0..device_count)
    .map(|i| {
      let device = nvml.device_by_index(i)?;

      let MemoryInfo { total, used, free, reserved, .. } = device.memory_info()?;
      let Utilization { gpu: gpu_util, memory: memory_util } = device.utilization_rates()?;

      let pci = device.pci_info()?;
      let pci_location = PciLocation {
        domain: (pci.domain as u16).into(),
        bus: (pci.bus as u8).into(),
        device: (pci.device as u8).into(),
        function: 0u8.into(),
      };

      Ok(Gpu {
        pci_address: format!("{:04x}:{:02x}:{:02x}.0", pci.domain, pci.bus, pci.device).into(),
        pci_location,
        name: device.name()?.into(),
        utilization: (gpu_util as u8).into(),
        temperature: (device.temperature(TemperatureSensor::Gpu)? as u8).into(),
        fan_speed: Some((device.fan_speed(0).unwrap_or(0) as u8).into()),
        memory: Memory {
          total: ((total / BYTES_PER_MIB) as u32).into(),
          used: ((used / BYTES_PER_MIB) as u32).into(),
          reserved: Some(((reserved / BYTES_PER_MIB) as u32).into()),
          free: ((free / BYTES_PER_MIB) as u32).into(),
          utilization: (memory_util as u8).into(),
        },
        power: Power {
          current_draw: (device.power_usage()? as f64 / MILLIWATTS_PER_WATT as f64).into(),
          limit: Some((device.power_management_limit()? as f64 / MILLIWATTS_PER_WATT as f64).into()),
        },
        pcie_link: PcieLink {
          generation: Generation {
            current: (device.current_pcie_link_gen()? as u8).into(),
            max: (device.max_pcie_link_gen()? as u8).into(),
          },
          width: Width {
            current: (device.current_pcie_link_width()? as u8).into(),
            max: (device.max_pcie_link_width()? as u8).into(),
          },
        },
      })
    })
    .collect::<Result<Vec<_>, GpuError>>()?;

  Ok(GpusOverview {
    driver_version: Some(driver_version.into()),
    count: (device_count as u8).into(),
    gpus: YangList { key_name: "pci_address", child_name: "gpu", children: gpus },
  })
}
