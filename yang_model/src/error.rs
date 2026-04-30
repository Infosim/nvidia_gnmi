use crate::gnmi::PathElem;

#[derive(Debug)]
pub enum YangError<'a> {
  EmptyPathExpected { head: &'a PathElem, tail: &'a [PathElem] },
  InvalidFieldName { gotten: &'a str, expected: &'static [&'static str] },
  InvalidListChildName { gotten: &'a str, expected: &'static str },
}

impl std::fmt::Display for YangError<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::EmptyPathExpected { head, tail } => {
        write!(f, "Expected empty path for Yang leaf, got {head:?} with remaining {tail:?}")
      }
      Self::InvalidFieldName { gotten, expected } => {
        write!(f, "Got invalid field name {gotten}, expected on of {}", expected.join(","))
      }
      Self::InvalidListChildName { gotten, expected } => {
        write!(f, "Got invalid list child name {gotten}, expected {expected}")
      }
    }
  }
}

impl std::error::Error for YangError<'_> {}

pub type YangResult<'a, T> = Result<T, YangError<'a>>;

impl From<YangError<'_>> for tonic::Status {
  fn from(yang_error: YangError) -> Self {
    log::error!("Internal YANG error: {yang_error}");
    tonic::Status::internal(format!("Internal error: {yang_error}"))
  }
}
