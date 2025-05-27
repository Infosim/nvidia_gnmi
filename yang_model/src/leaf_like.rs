use serde_json::{Value as JsonValue, json};

use crate::gnmi::{TypedValue, typed_value};

pub trait YangLeafLike {
  fn get_value(&self) -> TypedValue;
  fn get_json_value(&self) -> JsonValue;
  fn check_value(&self, _value: &str) -> bool {
    false
  }
}

impl YangLeafLike for String {
  fn get_value(&self) -> TypedValue {
    TypedValue { value: Some(typed_value::Value::StringVal(self.to_string())) }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }

  fn check_value(&self, value: &str) -> bool {
    self == value
  }
}

impl YangLeafLike for u8 {
  fn get_value(&self) -> TypedValue {
    TypedValue { value: Some(typed_value::Value::UintVal((*self).into())) }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for u16 {
  fn get_value(&self) -> TypedValue {
    TypedValue { value: Some(typed_value::Value::UintVal((*self).into())) }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for u32 {
  fn get_value(&self) -> TypedValue {
    TypedValue { value: Some(typed_value::Value::UintVal((*self).into())) }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for u64 {
  fn get_value(&self) -> TypedValue {
    TypedValue { value: Some(typed_value::Value::UintVal(*self)) }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for f64 {
  fn get_value(&self) -> TypedValue {
    TypedValue { value: Some(typed_value::Value::DoubleVal(*self)) }
  }

  fn get_json_value(&self) -> JsonValue {
    json!(self)
  }
}
