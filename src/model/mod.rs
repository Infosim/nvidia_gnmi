#[derive(Debug)]
#[allow(dead_code)]
pub struct MemoryStats {
  pub total: u32,
  pub used: u32,
  pub reserved: u32,
  pub free: u32,
  pub utilization: u8,
  pub temperature: Option<u8>,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct PCIeLinkState {
  pub current_gen: u8,
  pub max_gen: u8,
  pub current_width: u8,
  pub max_width: u8,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Power {
  pub current_draw: f32,
  pub limit: f32,
}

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

#[derive(Debug)]
#[allow(dead_code)]
pub struct GPUsOverview {
  pub driver_version: String,
  pub count: u8,
  pub gpus: Vec<GPU>,
}
