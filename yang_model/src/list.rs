use std::fmt::Debug;

use serde_json::Value as JsonValue;

use super::{YangContainer, YangElement, YangError, YangResult};

#[derive(Debug)]
pub struct YangList<T: YangContainer> {
  pub key_name: &'static str,
  pub child_name: &'static str,
  pub children: Vec<T>,
}

impl<T: YangContainer> YangList<T> {
  fn check_list_child_key(&self, container: &T, key_value: &str) -> bool {
    let Some(child_value) = container.get_value(self.key_name) else {
      eprintln!("YangList key of child isn't defined!");
      return false;
    };

    child_value.check_list_key(key_value)
  }
}

impl<T: YangContainer + Debug> YangElement for YangList<T> {
  fn as_dyn(&self) -> &dyn YangElement {
    self
  }

  fn walk_path<'a>(
    &'a self,
    name: &str,
    key: &std::collections::HashMap<String, String>,
    tail: &[crate::gnmi::PathElem],
  ) -> super::YangResult<Vec<&'a dyn YangElement>> {
    if name != self.child_name {
      return Err(YangError::InvalidListChildName);
    }

    if let Some(key_value) = key.get(self.key_name) {
      // get child container with correct key!

      self
        .children
        .iter()
        .find(|child| self.check_list_child_key(child, key_value))
        .ok_or_else(|| todo!())?
        .accept_path(tail)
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
    // FIXME: should have returned *all* children in calling method
    todo!()
  }

  fn get_json_value(&self) -> serde_json::Value {
    JsonValue::Array(self.children.iter().map(YangElement::get_json_value).collect())
  }
}
