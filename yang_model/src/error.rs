#[derive(Debug)]
pub enum YangError {
  EmptyPathExpected,
  InvalidFieldName { gotten: String, expected: &'static [&'static str] },
  InvalidListChildName { gotten: String, expected: &'static str },
}

impl std::fmt::Display for YangError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::EmptyPathExpected => todo!(),
      Self::InvalidFieldName { gotten, expected } => {
        write!(f, "Got invalid field name {gotten}, expected on of {}", expected.join(","))
      }
      Self::InvalidListChildName { gotten, expected } => {
        write!(f, "Got invalid list child name {gotten}, expected {expected}")
      }
    }
  }
}

impl std::error::Error for YangError {}

pub type YangResult<T> = Result<T, YangError>;

impl From<YangError> for tonic::Status {
  fn from(yang_error: YangError) -> Self {
    eprintln!("Internal yang error: {yang_error}");
    tonic::Status::internal(format!("Internal error: {yang_error}!"))
  }
}
