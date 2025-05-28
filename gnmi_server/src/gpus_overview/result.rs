use log::error;
use std::{
  io::Error as IOError,
  num::{ParseFloatError, ParseIntError},
};

use csv::Error as CsvError;

pub type NvidiaSmiResult<T> = Result<T, NvidiaSmiError>;

#[derive(Debug)]
#[allow(dead_code)]
pub enum NvidiaSmiError {
  NoGPU,
  IO(IOError),
  Csv(CsvError),
  CsvFieldMissing(&'static str),
  ProcessCode,
  ParseInt(ParseIntError),
  ParseFloat(ParseFloatError),
}

impl std::fmt::Display for NvidiaSmiError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{:?}", self)
    //todo!()
  }
}

impl std::error::Error for NvidiaSmiError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      Self::Csv(err) => Some(err),
      Self::IO(err) => Some(err),
      Self::ParseInt(err) => Some(err),
      Self::ParseFloat(err) => Some(err),
      _ => None,
    }
  }
}

impl From<IOError> for NvidiaSmiError {
  fn from(value: IOError) -> Self {
    Self::IO(value)
  }
}

impl From<CsvError> for NvidiaSmiError {
  fn from(value: CsvError) -> Self {
    Self::Csv(value)
  }
}

/*
impl From<ParseIntError> for NvidiaSmiError {
  fn from(value: ParseIntError) -> Self {
    error!(value:err; "Error while parsing int!");
    Self::ParseInt(value)
  }
}
  */

impl From<ParseFloatError> for NvidiaSmiError {
  fn from(value: ParseFloatError) -> Self {
    error!(value:err; "Error while parsing float!");
    Self::ParseFloat(value)
  }
}

impl From<NvidiaSmiError> for tonic::Status {
  fn from(value: NvidiaSmiError) -> Self {
    error!(value:err; "Error while querying nvidia-smi");
    Self::from_error(Box::new(value))
  }
}
