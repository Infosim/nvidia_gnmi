use std::collections::HashMap;

use serde_json::Value as JsonValue;

use super::{YangResult, element::YangElement};
use crate::gnmi::{PathElem, TypedValue, typed_value::Value as TypedVal};

#[derive(Debug)]
pub enum YangLeaf {
  #[allow(dead_code)]
  Boolean(bool),
  #[allow(dead_code)]
  Int8(i8),
  #[allow(dead_code)]
  Int16(i16),
  #[allow(dead_code)]
  Int32(i32),
  #[allow(dead_code)]
  Int64(i64),
  UInt8(u8),
  UInt16(u16),
  UInt32(u32),
  UInt64(u64),
  Double(f64),
  String(String),
  #[allow(dead_code)]
  Option(Option<Box<YangLeaf>>),
}

impl YangLeaf {
  pub fn uint8_box(value: u8) -> Box<Self> {
    Box::new(Self::UInt8(value))
  }

  #[allow(dead_code)]
  pub fn uint16_box(value: u16) -> Box<Self> {
    Box::new(Self::UInt16(value))
  }

  pub fn uint32_box(value: u32) -> Box<Self> {
    Box::new(Self::UInt32(value))
  }

  #[allow(dead_code)]
  pub fn uint64(value: u64) -> Box<Self> {
    Box::new(Self::UInt64(value))
  }

  pub fn double64_box(value: f64) -> Box<Self> {
    Box::new(Self::Double(value))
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
      Self::Int8(value) => Some(TypedVal::IntVal((*value).into())),
      Self::Int16(value) => Some(TypedVal::IntVal((*value).into())),
      Self::Int32(value) => Some(TypedVal::IntVal((*value).into())),
      Self::Int64(value) => Some(TypedVal::IntVal(*value)),
      Self::UInt8(value) => Some(TypedVal::UintVal((*value).into())),
      Self::UInt16(value) => Some(TypedVal::UintVal((*value).into())),
      Self::UInt32(value) => Some(TypedVal::UintVal((*value).into())),
      Self::UInt64(value) => Some(TypedVal::UintVal(*value)),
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
      Self::Int8(value) => serde_json::json!(value),
      Self::Int16(value) => serde_json::json!(value),
      Self::Int32(value) => serde_json::json!(value),
      Self::Int64(value) => serde_json::json!(value),
      Self::UInt8(value) => serde_json::json!(value),
      Self::UInt16(value) => serde_json::json!(value),
      Self::UInt32(value) => serde_json::json!(value),
      Self::UInt64(value) => serde_json::json!(value),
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

    assert!(YangLeaf::Int8(1).check_list_key("asdf") == false);
    assert!(YangLeaf::Int16(1).check_list_key("asdf") == false);
    assert!(YangLeaf::Int32(1).check_list_key("asdf") == false);
    assert!(YangLeaf::Int64(1).check_list_key("asdf") == false);

    assert!(YangLeaf::UInt8(1).check_list_key("asdf") == false);
    assert!(YangLeaf::UInt16(1).check_list_key("asdf") == false);
    assert!(YangLeaf::UInt32(1).check_list_key("asdf") == false);
    assert!(YangLeaf::UInt64(1).check_list_key("asdf") == false);

    assert!(YangLeaf::Double(1.0).check_list_key("asdf") == false);

    assert!(YangLeaf::String("asdf".to_string()).check_list_key("asdf"));
    assert!(YangLeaf::String("1234".to_string()).check_list_key("asdf") == false);

    // panic!("TODO!");
  }
}
