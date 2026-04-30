use log::error;
use nvml_wrapper::error::NvmlError;

#[derive(Debug)]
pub enum GpuError {
  NvmlError(NvmlError),
}

impl std::fmt::Display for GpuError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::NvmlError(err) => write!(f, "NVML error: {err}"),
    }
  }
}

impl std::error::Error for GpuError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      Self::NvmlError(err) => Some(err),
    }
  }
}

impl From<NvmlError> for GpuError {
  fn from(value: NvmlError) -> Self {
    Self::NvmlError(value)
  }
}

impl From<GpuError> for tonic::Status {
  fn from(value: GpuError) -> Self {
    error!(value:err; "Error while querying GPU data via NVML");
    Self::from_error(Box::new(value))
  }
}
