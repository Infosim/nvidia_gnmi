mod container;
mod definition;
mod element;
mod error;
mod leaf;
mod leaf_like;
mod list;

mod gnmi_ext {
  #![allow(clippy::all)]
  tonic::include_proto!("gnmi_ext");
}

pub mod gnmi {
  #![allow(clippy::all)]
  tonic::include_proto!("gnmi");
}

pub use yang_macros::YangContainer;

pub use self::{
  container::YangContainer,
  definition::{
    HasYangDefinition, YangContainerDefinition, YangDefinition, YangLeafDefiniton, YangLeafListDefinition,
    YangListDefinition,
  },
  element::YangElement,
  error::{YangError, YangResult},
  leaf::YangLeaf,
  list::YangList,
};
