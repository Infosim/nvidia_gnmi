use yang_model::YangList;

use crate::{
  gpus_overview::NvidiaSmiResult,
  model::{Gpu, GpusOverview, Memory, PcieLink, Power},
};

pub fn get_gpus_overview() -> NvidiaSmiResult<GpusOverview> {
  Ok(GpusOverview {
    driver_version: "535.247.01".into(),
    count: 3.into(),
    gpus: YangList {
      key_name: "pci_bus_id",
      child_name: "gpu",
      children: vec![
        Gpu {
          pci_bus_id: "0x21".into(),
          name: "NVIDIA GeForce RTX 4090".into(),
          fan_speed: 0.into(),
          temperature: 51.into(),
          utilization: 0.into(),
          pcie_link: PcieLink::default(),
          memory: Memory::rtx_4090(),
          power: Power::rtx_4090(32.56),
        },
        Gpu {
          pci_bus_id: "0xC1".into(),
          name: "NVIDIA RTX 4000 Ada Generation".into(),
          fan_speed: 30.into(),
          temperature: 45.into(),
          utilization: 0.into(),
          pcie_link: PcieLink::default(),
          memory: Memory::rtx_4000_ada(),
          power: Power::rtx_4000_ada(13.14),
        },
        Gpu {
          pci_bus_id: "0xE1".into(),
          name: "NVIDIA RTX 4000 Ada Generation".into(),
          fan_speed: 30.into(),
          temperature: 41.into(),
          utilization: 0.into(),
          pcie_link: PcieLink::default(),
          memory: Memory::rtx_4000_ada(),
          power: Power::rtx_4000_ada(11.62),
        },
      ],
    },
  })
}
