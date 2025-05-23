mod container;
mod element;
mod error;
mod leaf;
mod list;

use serde_json::Value as JsonValue;

pub use self::container::YangContainer;
use self::element::YangElementTrait;
pub use self::error::{YangError, YangResult};
pub use self::leaf::YangLeaf;
pub use self::list::YangList;

use crate::gnmi::{PathElem, TypedValue};

#[derive(Debug)]
pub enum YangElement {
  Container(YangContainer),
  Leaf(YangLeaf),
  List(YangList),
  /* LeafList(YangLeafList) */
}

impl YangElement {
  pub fn get_value(&self) -> Option<TypedValue> {
    match self {
      Self::Container(container) => container.get_value(),
      Self::Leaf(leaf) => leaf.get_value(),
      Self::List(list) => list.get_value(),
    }
  }

  pub fn accept_path(&self, path_elems: &[PathElem]) -> YangResult<Vec<&YangElement>> {
    let Some((PathElem { name, key }, tail)) = path_elems.split_first() else {
      // end of path reached -> this element was requested!
      return Ok(vec![self]);
    };

    match self {
      YangElement::Leaf(_) => Err(YangError::EmptyPathExpected),
      YangElement::Container(yang_container) => yang_container.walk_path(name, key, tail),
      YangElement::List(list) => list.walk_path(name, key, tail),
    }
  }

  pub fn get_json_value(&self) -> JsonValue {
    match self {
      YangElement::Container(container) => container.get_json_value(),
      YangElement::List(list) => list.get_json_value(),
      YangElement::Leaf(leaf) => leaf.get_json_value(),
    }
  }
}

impl From<String> for YangElement {
  fn from(value: String) -> Self {
    Self::Leaf(YangLeaf::String(value))
  }
}

impl From<&str> for YangElement {
  fn from(value: &str) -> Self {
    Self::Leaf(YangLeaf::String(value.to_string()))
  }
}

impl From<u32> for YangElement {
  fn from(value: u32) -> Self {
    Self::Leaf(YangLeaf::Int(value.into()))
  }
}

impl From<f32> for YangElement {
  fn from(value: f32) -> Self {
    Self::Leaf(YangLeaf::Double(value.into()))
  }
}
