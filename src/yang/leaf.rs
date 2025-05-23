use serde_json::Value as JsonValue;

use super::element::YangElementTrait;
use crate::gnmi::{TypedValue, typed_value::Value as TypedVal};

#[derive(Debug)]
pub enum YangLeaf {
  Boolean(bool),
  Int(i64),
  UInt(u64),
  Double(f64),
  String(String),
  Option(Option<Box<YangLeaf>>),
}

impl YangElementTrait for YangLeaf {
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
