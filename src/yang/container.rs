use std::{collections::HashMap, fmt::Debug};

use super::{YangElement, YangError, YangResult};
use crate::gnmi::{PathElem, TypedValue, typed_value};

pub trait YangContainer {
  fn get_value(&self, name: &str) -> Option<&dyn YangElement>;

  fn all_values(&self) -> Vec<(&'static str, &dyn YangElement)>;
}

impl<T: YangContainer + Debug> YangElement for T {
  fn as_dyn(&self) -> &dyn YangElement {
    self
  }

  fn walk_path<'a>(
    &'a self,
    name: &str,
    _key: &HashMap<String, String>,
    tail: &[PathElem],
  ) -> YangResult<Vec<&'a dyn YangElement>> {
    self
      .get_value(name)
      .ok_or_else(|| YangError::InvalidFieldName(name.to_string()))?
      .accept_path(tail)
  }

  fn get_value(&self) -> Option<TypedValue> {
    let json_obj = self.get_json_value();

    Some(TypedValue {
      value: Some(typed_value::Value::JsonVal(
        serde_json::to_string(&json_obj).unwrap().into_bytes(),
      )),
    })
  }

  fn get_json_value(&self) -> serde_json::Value {
    self
      .all_values()
      .iter()
      .map(|(key, value)| (key.to_string(), value.get_json_value()))
      .collect()
  }
}
