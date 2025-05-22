#[derive(Debug)]
#[allow(dead_code)]
pub struct PCIeLinkState {
  pub current_gen: u8,
  pub max_gen: u8,
  pub current_width: u8,
  pub max_width: u8,
}
