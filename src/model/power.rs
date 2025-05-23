use crate::yang::{YangContainer, YangLeaf};

#[derive(Debug)]
pub struct Power {
  pub current_draw: YangLeaf<f64>,
  pub limit: YangLeaf<f64>,
}

impl YangContainer for Power {
  fn get_value(&self, name: &str) -> Option<&dyn crate::yang::YangElement> {
    match name {
      "current_draw" => Some(&self.current_draw),
      "limit" => Some(&self.limit),
      _ => None,
    }
  }

  fn all_values(&self) -> Vec<(&'static str, &dyn crate::yang::YangElement)> {
    vec![("current_draw", &self.current_draw), ("limit", &self.limit)]
  }
}
