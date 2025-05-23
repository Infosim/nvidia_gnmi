use crate::yang::{YangContainer, YangLeaf};

#[derive(Debug)]
pub struct PcieLink {
  pub current_gen: YangLeaf<u8>,
  pub max_gen: YangLeaf<u8>,
  pub current_width: YangLeaf<u8>,
  pub max_width: YangLeaf<u8>,
}

impl YangContainer for PcieLink {
  fn get_value(&self, name: &str) -> Option<&dyn crate::yang::YangElement> {
    match name {
      "current_gen" => Some(&self.current_gen),
      "max_gen" => Some(&self.max_gen),
      "current_width" => Some(&self.current_width),
      "max_width" => Some(&self.max_width),
      _ => None,
    }
  }

  fn all_values(&self) -> Vec<(&'static str, &dyn crate::yang::YangElement)> {
    vec![
      ("current_gen", &self.current_gen),
      ("max_gen", &self.max_gen),
      ("current_width", &self.current_width),
      ("max_width", &self.max_width),
    ]
  }
}
