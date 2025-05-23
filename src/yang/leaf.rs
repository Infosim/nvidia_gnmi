use std::collections::HashMap;

use serde_json::Value as JsonValue;

use super::{YangResult, element::YangElement};
use crate::gnmi::{PathElem, TypedValue, typed_value::Value as TypedVal};

#[derive(Debug)]
#[allow(dead_code)]
pub enum YangLeaf {
  Boolean(bool),
  Int(i64),
  UInt(u64),
  Double(f64),
  String(String),
  Option(Option<Box<YangLeaf>>),
}

impl YangLeaf {
  pub fn uint_box(value: u32) -> Box<Self> {
    Box::new(Self::UInt(value.into()))
  }

  pub fn double_box(value: f32) -> Box<Self> {
    Box::new(Self::Double(value.into()))
  }

  pub fn str_box(value: &str) -> Box<Self> {
    Box::new(Self::String(value.to_string()))
  }
}

impl YangElement for YangLeaf {
  fn as_dyn(&self) -> &dyn YangElement {
    self
  }

  fn check_list_key(&self, key_value: &str) -> bool {
    match self {
      Self::String(value) => value == key_value,
      _ => false,
    }
  }

  fn walk_path<'a>(
    &'a self,
    _name: &str,
    _key: &HashMap<String, String>,
    _tail: &[PathElem],
  ) -> YangResult<Vec<&'a dyn YangElement>> {
    todo!()
  }

  fn get_value(&self) -> Option<TypedValue> {
    let value = match self {
      Self::Boolean(value) => Some(TypedVal::BoolVal(*value)),
      Self::Int(value) => Some(TypedVal::IntVal(*value)),
      Self::UInt(value) => Some(TypedVal::UintVal(*value)),
      Self::Double(value) => Some(TypedVal::DoubleVal(*value)),
      Self::String(value) => Some(TypedVal::StringVal(value.to_owned())),
      Self::Option(option_value) => option_value
        .as_ref()
        .and_then(|leaf_value| leaf_value.get_value())
        .and_then(|tv| tv.value),
    }?;

    Some(TypedValue { value: Some(value) })
  }

  fn get_json_value(&self) -> JsonValue {
    match self {
      Self::Boolean(value) => JsonValue::Bool(*value),
      Self::Int(value) => serde_json::json!(value),
      Self::UInt(value) => serde_json::json!(value),
      Self::Double(value) => serde_json::json!(value),
      Self::String(value) => JsonValue::String(value.to_string()),
      Self::Option(optional_leaf) => match optional_leaf {
        None => JsonValue::Null,
        Some(leaf_value) => leaf_value.get_json_value(),
      },
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_check_list_key() {
    assert!(YangLeaf::Boolean(false).check_list_key("asdf") == false);
    assert!(YangLeaf::Boolean(true).check_list_key("asdf") == false);

    assert!(YangLeaf::Int(1).check_list_key("asdf") == false);
    assert!(YangLeaf::UInt(1).check_list_key("asdf") == false);

    assert!(YangLeaf::Double(1.0).check_list_key("asdf") == false);

    assert!(YangLeaf::String("asdf".to_string()).check_list_key("asdf"));
    assert!(YangLeaf::String("1234".to_string()).check_list_key("asdf") == false);

    // panic!("TODO!");
  }
}
