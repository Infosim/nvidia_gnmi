#[derive(Debug)]
pub enum YangError {
  EmptyPathExpected,
  InvalidFieldName(String),
  InvalidListChildName,
}

pub type YangResult<T> = Result<T, YangError>;

impl From<YangError> for tonic::Status {
  fn from(value: YangError) -> Self {
    eprintln!("Internal yang error: {value:?}");
    tonic::Status::internal("Internal error!")
  }
}
