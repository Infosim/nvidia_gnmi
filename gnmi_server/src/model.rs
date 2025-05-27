use yang_model::{YangContainer, YangLeaf, YangList};

#[derive(Debug, YangContainer)]
pub struct Memory {
  pub total: YangLeaf<u32>,
  pub used: YangLeaf<u32>,
  pub reserved: YangLeaf<u32>,
  pub free: YangLeaf<u32>,
  pub utilization: YangLeaf<u8>,
}

#[cfg(feature = "fake")]
impl Memory {
  pub fn rtx_4000_ada() -> Self {
    Self { free: 20149.into(), reserved: 4.into(), total: 20475.into(), used: 4.into(), utilization: 0.into() }
  }

  pub fn rtx_4090() -> Self {
    Self { free: 24210.into(), reserved: 3.into(), total: 24564.into(), used: 3.into(), utilization: 0.into() }
  }
}

#[derive(Debug, YangContainer)]
pub struct Power {
  pub current_draw: YangLeaf<f64>,
  pub limit: YangLeaf<u32>,
}

#[cfg(feature = "fake")]
impl Power {
  pub fn rtx_4000_ada(current_draw: f64) -> Self {
    Self { current_draw: current_draw.into(), limit: 130.into() }
  }

  pub fn rtx_4090(current_draw: f64) -> Self {
    Self { current_draw: current_draw.into(), limit: 480.into() }
  }
}

#[derive(Debug, YangContainer)]
pub struct PcieLink {
  pub current_gen: YangLeaf<u8>,
  pub max_gen: YangLeaf<u8>,
  pub current_width: YangLeaf<u8>,
  pub max_width: YangLeaf<u8>,
}

#[cfg(feature = "fake")]
impl Default for PcieLink {
  fn default() -> Self {
    Self { current_gen: 1.into(), max_gen: 4.into(), current_width: 4.into(), max_width: 16.into() }
  }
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
