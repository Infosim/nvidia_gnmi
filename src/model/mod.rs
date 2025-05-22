mod gpu;
mod memory;
mod pcie_link;
mod power;

pub use self::{gpu::GPU, memory::MemoryStats, pcie_link::PCIeLinkState, power::Power};

#[derive(Debug)]
#[allow(dead_code)]
pub struct GPUsOverview {
  pub driver_version: String,
  pub count: u8,
  pub gpus: Vec<GPU>,
}
