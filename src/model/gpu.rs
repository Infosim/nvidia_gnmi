use super::{MemoryStats, PCIeLinkState, Power};

#[derive(Debug)]
#[allow(dead_code)]
pub struct GPU {
  // Hexadezimal number
  pub pci_bus_id: String,
  pub name: String,
  pub utilization: u8,
  pub temperature: u8,
  pub fan_speed: u8,
  pub memory: MemoryStats,
  pub power: Power,
  pub pci_link: PCIeLinkState,
}
