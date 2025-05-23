use std::{collections::HashMap, fmt::Debug};

use serde_json::Value as JsonValue;

use crate::gnmi::{PathElem, TypedValue};

use super::YangResult;

pub trait YangElement: Debug {
  /// Needed for technical constraints, just return self...
  fn as_dyn(&self) -> &dyn YangElement;

  fn walk_path<'a>(
    &'a self,
    name: &str,
    key: &HashMap<String, String>,
    tail: &[PathElem],
  ) -> YangResult<Vec<&'a dyn YangElement>>;

  fn accept_path<'a>(&'a self, path_elems: &[PathElem]) -> YangResult<Vec<&'a dyn YangElement>> {
    let Some((PathElem { name, key }, tail)) = path_elems.split_first() else {
      // end of path reached -> this element was requested!
      return Ok(vec![self.as_dyn()]);
    };

    self.walk_path(name, key, tail)
  }

  fn get_value(&self) -> Option<TypedValue>;

  fn get_json_value(&self) -> JsonValue;

  fn check_list_key(&self, _key_value: &str) -> bool {
    false
  }
}
