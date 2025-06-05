#[cfg(feature = "fake")]
mod faked;
#[cfg(not(feature = "fake"))]
mod nvidia_smi;
mod result;

#[cfg(feature = "fake")]
pub use self::faked::get_gpus_overview;
#[cfg(not(feature = "fake"))]
pub use self::nvidia_smi::get_gpus_overview;
pub use self::result::{NvidiaSmiError, NvidiaSmiResult};
