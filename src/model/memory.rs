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
