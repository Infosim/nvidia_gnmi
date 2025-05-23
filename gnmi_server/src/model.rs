use yang_macros::YangContainer;

use crate::yang::{YangContainer, YangLeaf, YangList};

#[derive(Debug, YangContainer)]
pub struct Memory {
  pub total: YangLeaf<u32>,
  pub used: YangLeaf<u32>,
  pub reserved: YangLeaf<u32>,
  pub free: YangLeaf<u32>,
  pub utilization: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct Power {
  pub current_draw: YangLeaf<f64>,
  pub limit: YangLeaf<f64>,
}

#[derive(Debug, YangContainer)]
pub struct PcieLink {
  pub current_gen: YangLeaf<u8>,
  pub max_gen: YangLeaf<u8>,
  pub current_width: YangLeaf<u8>,
  pub max_width: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct Gpu {
  pub pci_bus_id: YangLeaf<String>,
  pub name: YangLeaf<String>,
  pub utilization: YangLeaf<u8>,
  pub temperature: YangLeaf<u8>,
  pub fan_speed: YangLeaf<u8>,
  pub memory: Memory,
  pub power: Power,
  pub pcie_link: PcieLink,
}

#[derive(Debug, YangContainer)]
pub struct GpusOverview {
  pub driver_version: YangLeaf<String>,
  pub count: YangLeaf<u8>,
  pub gpus: YangList<Gpu>,
}
