use crate::yang::{YangContainer, YangLeaf};

#[derive(Debug)]
pub struct Memory {
  pub total: YangLeaf<u32>,
  pub used: YangLeaf<u32>,
  pub reserved: YangLeaf<u32>,
  pub free: YangLeaf<u32>,
  pub utilization: YangLeaf<u8>,
}

impl YangContainer for Memory {
  fn get_value(&self, name: &str) -> Option<&dyn crate::yang::YangElement> {
    match name {
      "total" => Some(&self.total),
      "used" => Some(&self.used),
      "reserved" => Some(&self.reserved),
      "free" => Some(&self.free),
      "utilization" => Some(&self.utilization),
      _ => None,
    }
  }

  fn all_values(&self) -> Vec<(&'static str, &dyn crate::yang::YangElement)> {
    vec![
      ("total", &self.total),
      ("used", &self.used),
      ("reserved", &self.reserved),
      ("free", &self.free),
      ("utilization", &self.utilization),
    ]
  }
}
