use serde_json::Value as JsonValue;

use super::{YangElement, YangResult};
use crate::element::WalkPathResult;
use crate::{
  YangError,
  gnmi::{PathElem, TypedValue},
  leaf_like::YangLeafLike,
};

#[derive(Debug)]
pub struct YangLeaf<T: YangLeafLike>(pub T);

impl<T: YangLeafLike + 'static + std::fmt::Debug> YangElement for YangLeaf<T> {
  fn as_dyn(&self) -> &dyn YangElement { self }

  fn walk_path<'a>(
    &'a self,
    _walked_path: Vec<PathElem>,
    head: &'a PathElem,
    tail: &'a [PathElem],
  ) -> YangResult<'a, Vec<WalkPathResult<'a>>> {
    Err(YangError::EmptyPathExpected { head, tail })
  }

  fn get_value(&self) -> Option<TypedValue> { Some(self.0.get_value()) }

  fn get_json_value(&self) -> JsonValue { self.0.get_json_value() }

  fn check_list_key(&self, key_value: &str) -> bool { self.0.check_value(key_value) }
}

impl<T: YangLeafLike + 'static + std::fmt::Debug> YangElement for Option<YangLeaf<T>> {
  fn as_dyn(&self) -> &dyn YangElement { self }

  fn walk_path<'a>(
    &'a self,
    _walked_path: Vec<PathElem>,
    head: &'a PathElem,
    tail: &'a [PathElem],
  ) -> YangResult<'a, Vec<WalkPathResult<'a>>> {
    Err(YangError::EmptyPathExpected { head, tail })
  }

  fn get_value(&self) -> Option<TypedValue> { self.as_ref().map(|leaf| leaf.0.get_value()) }

  fn get_json_value(&self) -> JsonValue {
    match self {
      Some(leaf) => leaf.0.get_json_value(),
      None => JsonValue::Null,
    }
  }

  fn is_present(&self) -> bool { self.is_some() }

  fn check_list_key(&self, key_value: &str) -> bool {
    self.as_ref().is_some_and(|leaf| leaf.0.check_value(key_value))
  }
}

impl From<&str> for YangLeaf<String> {
  fn from(val: &str) -> YangLeaf<String> { YangLeaf(val.into()) }
}

impl<T> From<T> for YangLeaf<T>
where T: YangLeafLike
{
  fn from(value: T) -> Self { YangLeaf(value) }
}
