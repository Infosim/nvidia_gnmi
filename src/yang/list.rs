use std::collections::HashMap;

use serde_json::Value as JsonValue;

use super::{YangContainer, YangError, YangResult, element::YangElement};
use crate::gnmi::{PathElem, TypedValue};

#[derive(Debug)]
pub struct YangList {
  pub key_name: &'static str,
  pub child_name: &'static str,
  pub children: Vec<YangContainer>,
}

impl YangList {
  fn check_list_child_key(&self, container: &YangContainer, key_value: &str) -> bool {
    let Some(child_value) = container.values.get(self.key_name) else {
      eprintln!("YangList key of child isn't defined!");
      return false;
    };

    child_value.check_list_key(key_value) /* ;
    

    let YangElement::Leaf(leaf) = child_value else {
    eprintln!("YangList key of child should be a leaf!");
    return false;
    };

    match leaf {
    YangLeaf::String(current_value) => current_value == key_value,
    _ => false,
    }
     */
  }
}

impl YangElement for YangList {
  fn as_dyn(&self) -> &dyn YangElement {
    self
  }

  fn walk_path<'a>(
    &'a self,
    name: &str,
    key: &HashMap<String, String>,
    tail: &[PathElem],
  ) -> YangResult<Vec<&'a dyn YangElement>> {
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

  fn get_value(&self) -> Option<TypedValue> {
    todo!()
  }

  fn get_json_value(&self) -> JsonValue {
    JsonValue::Array(self.children.iter().map(YangElement::get_json_value).collect())
  }
}
