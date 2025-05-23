use crate::yang::{YangContainer, YangElement, YangLeaf};

use super::{Memory, PcieLink, Power};

#[derive(Debug)]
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

impl YangContainer for Gpu {
  fn get_value(&self, name: &str) -> Option<&dyn YangElement> {
    match name {
      "pci_bus_id" => Some(&self.pci_bus_id),
      "name" => Some(&self.name),
      "utilization" => Some(&self.utilization),
      "temperature" => Some(&self.temperature),
      "fan_speed" => Some(&self.fan_speed),
      "memory" => Some(&self.memory),
      "power" => Some(&self.power),
      "pcie_link" => Some(&self.pcie_link),
      _ => None,
    }
  }

  fn all_values(&self) -> Vec<(&'static str, &dyn YangElement)> {
    vec![
      ("pci_bus_id", &self.pci_bus_id),
      ("name", &self.name),
      ("utilization", &self.utilization),
      ("temperature", &self.temperature),
      ("fan_speed", &self.fan_speed),
      ("memory", &self.memory),
      ("power", &self.power),
      ("pcie_link", &self.pcie_link),
    ]
  }
}
