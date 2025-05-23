use tonic::Status as TonicStatus;

#[derive(Debug)]
pub enum YangError {
  EmptyPathExpected,
  InvalidFieldName(String),
  InvalidListChildName,
}

pub type YangResult<T> = Result<T, YangError>;

impl From<YangError> for TonicStatus {
  fn from(value: YangError) -> Self {
    eprintln!("Internal yang error: {value:?}");
    TonicStatus::internal("Internal error!")
  }
}
