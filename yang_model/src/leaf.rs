use std::{collections::HashMap, fmt::Debug};

use serde_json::Value as JsonValue;

use super::{YangElement, YangResult};
use crate::{
  YangError,
  gnmi::{PathElem, TypedValue},
  leaf_like::YangLeafLike,
};

#[derive(Debug)]
pub struct YangLeaf<T: YangLeafLike>(pub T);

impl<T: YangLeafLike + 'static + Debug> YangElement for YangLeaf<T> {
  fn as_dyn(&self) -> &dyn YangElement {
    self
  }

  fn check_list_key(&self, key_value: &str) -> bool {
    self.0.check_value(key_value)
  }

  fn walk_path<'a>(
    &'a self,
    _name: &str,
    _key: &HashMap<String, String>,
    _tail: &[PathElem],
  ) -> YangResult<Vec<&'a dyn YangElement>> {
    Err(YangError::EmptyPathExpected)
    // todo!()
  }

  fn get_value(&self) -> Option<TypedValue> {
    Some(self.0.get_value())
  }

  fn get_json_value(&self) -> JsonValue {
    self.0.get_json_value()
  }
}

impl From<&str> for YangLeaf<String> {
  fn from(val: &str) -> YangLeaf<String> {
    YangLeaf(val.into())
  }
}

impl<T> From<T> for YangLeaf<T>
where
  T: YangLeafLike,
{
  fn from(value: T) -> Self {
    YangLeaf(value)
  }
}
