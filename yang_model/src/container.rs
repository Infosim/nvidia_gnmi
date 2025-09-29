use log::{error, warn};
use tap::TapFallible;

use super::{YangElement, YangError, YangResult};
use crate::element::WalkPathResult;
use crate::gnmi::{PathElem, TypedValue, typed_value};

pub trait YangContainer {
  fn get_field_names(&self) -> &'static [&'static str];
  fn get_value(&self, name: &str) -> Option<&dyn YangElement>;
  fn all_values(&self) -> Vec<(&'static str, &dyn YangElement)>;
}

impl<T: YangContainer + std::fmt::Debug> YangElement for T {
  fn as_dyn(&self) -> &dyn YangElement { self }

  fn walk_path<'a>(
    &'a self,
    walked_path: Vec<PathElem>,
    PathElem { name, key }: &'a PathElem,
    tail: &'a [PathElem],
  ) -> YangResult<'a, Vec<WalkPathResult<'a>>> {
    if !key.is_empty() {
      warn!(key:serde; "Empty key for YangContainer expected, got {key:?}");
    }

    // (&mut walked_path).push(PathElem { name, key });

    let mut new_walked_path: Vec<PathElem> = walked_path.clone();
    new_walked_path.push(PathElem { name: name.to_string(), key: key.clone() });

    self
      .get_value(name)
      .ok_or_else(|| YangError::InvalidFieldName {
        gotten: name,
        expected: self.get_field_names(),
      })?
      .accept_path(new_walked_path, tail)
  }

  fn get_value(&self) -> Option<TypedValue> {
    let json_obj = self.get_json_value();

    let str_json = serde_json::to_string(&json_obj)
      .tap_err(|err| error!("Couldn't serialize {json_obj:?}: {err:?}"))
      .ok()?;

    Some(TypedValue { value: Some(typed_value::Value::JsonVal(str_json.into_bytes())) })
  }

  fn get_json_value(&self) -> serde_json::Value {
    self.all_values().iter().map(|(key, value)| (key.to_string(), value.get_json_value())).collect()
  }
}
