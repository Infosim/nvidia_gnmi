use std::fmt::Debug;

use serde_json::Value as JsonValue;

use super::YangResult;
use crate::gnmi::{PathElem, TypedValue};

pub type WalkPathResult<'a> = (Vec<PathElem>, &'a dyn YangElement);

pub trait YangElement: Debug {
  /// Needed for technical constraints, just return self...
  fn as_dyn(&self) -> &dyn YangElement;

  fn walk_path<'a>(
    &'a self,
    walked_path: Vec<PathElem>,
    head: &'a PathElem,
    tail: &'a [PathElem],
  ) -> YangResult<'a, Vec<WalkPathResult<'a>>>;

  fn accept_path<'a>(
    &'a self,
    walked_path: Vec<PathElem>,
    path_elems: &'a [PathElem],
  ) -> YangResult<'a, Vec<WalkPathResult<'a>>> {
    let Some((head, tail)) = path_elems.split_first() else {
      // end of path reached -> this element was requested!
      return Ok(vec![(walked_path, self.as_dyn())]);
    };

    self.walk_path(walked_path, head, tail)
  }

  fn get_value(&self) -> Option<TypedValue>;

  fn get_json_value(&self) -> JsonValue;

  fn is_present(&self) -> bool { true }

  fn check_list_key(&self, _key_value: &str) -> bool { false }
}
