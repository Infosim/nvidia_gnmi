use crate::yang::{YangContainer, YangElement, YangLeaf, YangList};

use super::Gpu;

#[derive(Debug)]
pub struct GPUOverview {
  pub driver_version: YangLeaf<String>,
  pub count: YangLeaf<u8>,
  pub gpus: YangList<Gpu>,
}

impl YangContainer for GPUOverview {
  fn get_value(&self, name: &str) -> Option<&dyn YangElement> {
    match name {
      "driver-version" => Some(&self.driver_version),
      "count" => Some(&self.count),
      "gpus" => Some(&self.gpus),
      _ => None,
    }
  }

  fn all_values(&self) -> Vec<(&'static str, &dyn YangElement)> {
    vec![
      ("driver-version", &self.driver_version),
      ("count", &self.count),
      ("gpus", &self.gpus),
    ]
  }
}
