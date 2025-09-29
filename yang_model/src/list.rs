use std::collections::HashMap;

use log::{error, warn};
use serde_json::Value as JsonValue;
use tap::TapFallible;

use super::{YangContainer, YangElement, YangError, YangResult};
use crate::element::WalkPathResult;
use crate::gnmi::{typed_value, PathElem, TypedValue};

#[derive(Debug)]
pub struct YangList<T> {
  pub key_name: &'static str,
  pub child_name: &'static str,
  pub children: Vec<T>,
}

pub trait YangListContainer: YangContainer {
  fn get_key(&self) -> &str;
}

impl<T: YangListContainer + std::fmt::Debug> YangElement for YangList<T> {
  fn as_dyn(&self) -> &dyn YangElement { self }

  fn walk_path<'a>(
    &'a self,
    walked_path: Vec<PathElem>,
    PathElem { name, key }: &'a PathElem,
    tail: &'a [PathElem],
  ) -> YangResult<'a, Vec<WalkPathResult<'a>>> {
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
          // FIXME: update walked_path!

          let mut new_walked_path = walked_path.clone();
          new_walked_path.push(PathElem {
            name: name.to_string(),
            key: HashMap::from([(self.key_name.to_string(), key_value.to_string())]),
          });

          return yang_container.accept_path(new_walked_path, tail);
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
          .map(|child| {
            let mut walked_path = walked_path.clone();
            walked_path.push(PathElem {
              name: name.to_string(),
              key: HashMap::from([(self.key_name.to_string(), child.get_key().to_string())]),
            });

            child.accept_path(walked_path, tail)
          })
          .collect::<Result<Vec<_>, _>>()?
          .into_iter()
          .flatten()
          .collect::<Vec<_>>(),
      )
    }
  }

  fn get_value(&self) -> Option<TypedValue> {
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
