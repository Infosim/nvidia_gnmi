use log::{error, warn};
use serde_json::Value as JsonValue;
use tap::TapFallible;

use super::{YangContainer, YangElement, YangError, YangResult};
use crate::gnmi::{PathElem, TypedValue, typed_value};

#[derive(Debug)]
pub struct YangList<T: YangContainer> {
  pub key_name: &'static str,
  pub child_name: &'static str,
  pub children: Vec<T>,
}

impl<T: YangContainer + std::fmt::Debug> YangElement for YangList<T> {
  fn as_dyn(&self) -> &dyn YangElement { self }

  fn walk_path<'a>(
    &'a self,
    PathElem { name, key }: &'a PathElem,
    tail: &'a [PathElem],
  ) -> YangResult<'a, Vec<&'a dyn YangElement>> {
    if name != self.child_name {
      return Err(YangError::InvalidListChildName { gotten: name, expected: self.child_name });
    }

    // None -> no (matching?) key was provided...
    if let Some(key_value) = key.get(self.key_name)
      && key_value != "*"
    {
      // get child container with correct key!

      for yang_container in &self.children {
        let Some(child_key_value) = yang_container.get_value(self.key_name) else {
          warn!("YangList child has no value for key element {}", self.key_name);
          continue;
        };

        if child_key_value.check_list_key(key_value) {
          return yang_container.accept_path(tail);
        }
      }

      warn!("No child with key {key:?} found!");
      Ok(Vec::new())
    } else {
      // no key / wrong key queried...

      Ok(
        self
          .children
          .iter()
          .map(|child| -> YangResult<Vec<&dyn YangElement>> { child.accept_path(tail) })
          .collect::<Result<Vec<_>, _>>()?
          .into_iter()
          .flatten()
          .collect::<Vec<_>>(),
      )
    }
  }

  fn get_value(&self) -> Option<crate::gnmi::TypedValue> {
    let json_val = self.get_json_value();

    let str_json = serde_json::to_string(&json_val)
      .tap_err(|err| error!("Could not serialize {json_val:?}: {err:?}"))
      .ok()?;

    Some(TypedValue { value: Some(typed_value::Value::JsonVal(str_json.into_bytes())) })
  }

  fn get_json_value(&self) -> serde_json::Value {
    JsonValue::Array(self.children.iter().map(YangElement::get_json_value).collect())
  }
}
