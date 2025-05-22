use crate::gnmi::TypedValue;
use serde_json::Value as JsonValue;

#[derive(Debug, PartialEq)]
pub enum YangLeaf {
  Boolean(bool),
  Int(i64),
  #[allow(dead_code)]
  Double(f64),
  String(String),
  Option(Box<Option<YangLeaf>>),
}

impl YangLeaf {
  pub fn get_value(&self) -> Option<TypedValue> {
    use crate::gnmi::typed_value::Value as TypedVal;

    let value = match self {
      Self::Boolean(value) => Some(TypedVal::BoolVal(*value)),
      Self::Int(value) => Some(TypedVal::IntVal(*value)),
      Self::Double(value) => Some(TypedVal::DoubleVal(*value)),
      Self::String(value) => Some(TypedVal::StringVal(value.to_owned())),
      Self::Option(option_value) => match &**option_value {
        None => None,
        Some(leaf_value) => leaf_value.get_value().map(|tv| tv.value)?,
      },
    }?;

    Some(TypedValue { value: Some(value) })
  }

  pub fn get_json_value(&self) -> JsonValue {
    match self {
      Self::Boolean(value) => JsonValue::Bool(*value),
      Self::Int(value) => serde_json::json!(value),
      Self::Double(value) => serde_json::json!(value),
      Self::String(value) => JsonValue::String(value.to_string()),
      Self::Option(optional_leaf) => match &**optional_leaf {
        None => JsonValue::Null,
        Some(leaf_value) => leaf_value.get_json_value(),
      },
    }
  }
}
