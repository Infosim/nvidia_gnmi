pub struct YangContainerDefinition {
  pub name: &'static str,
  pub children: Vec<YangDefinition>,
  pub description: Option<&'static str>,
}

pub struct YangListDefinition {
  pub name: &'static str,
  pub keys: Vec<&'static str>,
  pub children: Vec<YangDefinition>,
}

pub struct YangLeafListDefinition {
  pub name: &'static str,
  pub r#type: &'static str,
}

pub struct YangLeafDefiniton {
  pub name: &'static str,
  pub r#type: &'static str,
  pub default: Option<&'static str>,
}

pub enum YangDefinition {
  Container(YangContainerDefinition),
  List(YangListDefinition),
  LeafList(YangLeafListDefinition),
  Leaf(YangLeafDefiniton),
}

pub trait HasYangDefinition {
  fn yang_definition() -> YangDefinition;
}
