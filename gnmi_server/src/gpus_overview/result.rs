use log::error;
#[cfg(feature = "nvml")]
use nvml_wrapper::error::NvmlError;

#[derive(Debug)]
pub enum GpuError {
  #[cfg(feature = "nvml")]
  NvmlError(NvmlError),
  IoError(std::io::Error),
  NoGpuFound,
}

impl std::fmt::Display for GpuError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      #[cfg(feature = "nvml")]
      Self::NvmlError(err) => write!(f, "NVML error: {err}"),
      Self::IoError(err) => write!(f, "I/O error: {err}"),
      Self::NoGpuFound => write!(f, "No supported GPU found (neither NVML nor AMD sysfs)"),
    }
  }
}

impl std::error::Error for GpuError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      #[cfg(feature = "nvml")]
      Self::NvmlError(err) => Some(err),
      Self::IoError(err) => Some(err),
      Self::NoGpuFound => None,
    }
  }
}

#[cfg(feature = "nvml")]
impl From<NvmlError> for GpuError {
  fn from(value: NvmlError) -> Self { Self::NvmlError(value) }
}

impl From<std::io::Error> for GpuError {
  fn from(value: std::io::Error) -> Self { Self::IoError(value) }
}

impl From<GpuError> for tonic::Status {
  fn from(value: GpuError) -> Self {
    error!(value:err; "Error while querying GPU data");
    Self::from_error(Box::new(value))
  }
}
