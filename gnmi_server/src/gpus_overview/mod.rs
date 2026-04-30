#[cfg(feature = "fake")]
mod faked;
#[cfg(not(feature = "fake"))]
mod nvml;
mod result;

#[cfg(not(feature = "fake"))]
use nvml_wrapper::Nvml;

pub use self::result::GpuError;

use crate::model::GpusOverview;

pub struct GpuSource {
  #[cfg(not(feature = "fake"))]
  nvml: Nvml,
}

impl GpuSource {
  pub fn init() -> Result<Self, GpuError> {
    Ok(Self {
      #[cfg(not(feature = "fake"))]
      nvml: Nvml::init()?,
    })
  }

  pub fn get_gpus_overview(&self) -> Result<GpusOverview, GpuError> {
    #[cfg(feature = "fake")]
    {
      faked::get_gpus_overview()
    }
    #[cfg(not(feature = "fake"))]
    {
      nvml::get_gpus_overview(&self.nvml)
    }
  }
}
