use serde_json::Value as JsonValue;
use std::collections::HashMap;

use crate::gnmi::{PathElem, TypedValue, typed_value};

use super::{YangElement, YangError, YangResult, element::YangElementTrait};

#[derive(Debug)]
pub struct YangContainer {
  pub values: HashMap<&'static str, YangElement>,
}

impl YangContainer {
  pub fn from<const N: usize>(values: [(&'static str, YangElement); N]) -> Self {
    Self {
      values: HashMap::from(values),
    }
  }

  pub fn walk_path(
    &self,
    name: &str,
    _key: &HashMap<String, String>,
    tail: &[PathElem],
  ) -> YangResult<Vec<&YangElement>> {
    self
      .values
      .get(name as &str)
      .ok_or_else(|| YangError::InvalidFieldName(name.to_string()))?
      .accept_path(tail)
  }
}

impl YangElementTrait for YangContainer {
  fn get_json_value(&self) -> JsonValue {
    self
      .values
      .iter()
      .map(|(key, value)| (key.to_string(), value.get_json_value()))
      .collect()
  }

  fn get_value(&self) -> Option<TypedValue> {
    let json_obj = JsonValue::Object(
      self
        .values
        .iter()
        .map(|(key, value)| (key.to_string(), value.get_json_value()))
        .collect(),
    );

    Some(TypedValue {
      value: Some(typed_value::Value::JsonVal(
        serde_json::to_string(&json_obj).unwrap().into_bytes(),
      )),
    })
  }
}
