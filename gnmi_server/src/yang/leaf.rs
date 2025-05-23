use std::{collections::HashMap, fmt::Debug};

use serde_json::{Value as JsonValue, json};

use crate::gnmi::{PathElem, TypedValue, typed_value};

use super::{YangElement, YangResult};

pub trait YangLeafLike {
  fn get_value(&self) -> TypedValue;
  fn get_json_value(&self) -> JsonValue;
  fn check_value(&self, _value: &str) -> bool {
    false
  }
}

#[derive(Debug)]
pub struct YangLeaf<T: YangLeafLike>(pub T);

impl<T: YangLeafLike + 'static + Debug> YangElement for YangLeaf<T> {
  fn as_dyn(&self) -> &dyn YangElement {
    self
  }

  fn check_list_key(&self, key_value: &str) -> bool {
    self.0.check_value(key_value)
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
    Some(self.0.get_value())
  }

  fn get_json_value(&self) -> JsonValue {
    self.0.get_json_value()
  }
}

impl YangLeafLike for String {
  fn get_value(&self) -> TypedValue {
    TypedValue {
      value: Some(typed_value::Value::StringVal(self.to_string())),
    }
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
    TypedValue {
      value: Some(typed_value::Value::UintVal((*self).into())),
    }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for u16 {
  fn get_value(&self) -> TypedValue {
    TypedValue {
      value: Some(typed_value::Value::UintVal((*self).into())),
    }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for u32 {
  fn get_value(&self) -> TypedValue {
    TypedValue {
      value: Some(typed_value::Value::UintVal((*self).into())),
    }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for u64 {
  fn get_value(&self) -> TypedValue {
    TypedValue {
      value: Some(typed_value::Value::UintVal(*self)),
    }
  }

  fn get_json_value(&self) -> serde_json::Value {
    json!(self)
  }
}

impl YangLeafLike for f64 {
  fn get_value(&self) -> TypedValue {
    TypedValue {
      value: Some(typed_value::Value::DoubleVal(*self)),
    }
  }

  fn get_json_value(&self) -> JsonValue {
    json!(self)
  }
}
