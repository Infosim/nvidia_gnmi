#[cfg(feature = "fake")]
mod faked;
#[cfg(not(feature = "fake"))]
mod amd_sysfs;
#[cfg(all(not(feature = "fake"), feature = "nvml"))]
mod nvml;
mod result;

#[cfg(all(not(feature = "fake"), feature = "nvml"))]
use nvml_wrapper::Nvml;

pub use self::result::GpuError;

#[cfg(not(feature = "fake"))]
pub(super) const BYTES_PER_MIB: u64 = 1_048_576;

use crate::model::GpusOverview;

pub struct GpuSource {
  #[cfg(not(feature = "fake"))]
  cards: Vec<amd_sysfs::AmdCard>,
  #[cfg(all(not(feature = "fake"), feature = "nvml"))]
  nvml: Nvml,
}

impl GpuSource {
  pub fn init() -> Result<Self, GpuError> {
    Ok(Self {
      #[cfg(not(feature = "fake"))]
      cards: amd_sysfs::discover_cards()?,
      #[cfg(all(not(feature = "fake"), feature = "nvml"))]
      nvml: Nvml::init()?,
    })
  }

  pub fn get_gpus_overview(&self) -> Result<GpusOverview, GpuError> {
    #[cfg(feature = "fake")]
    return faked::get_gpus_overview();

    #[cfg(all(not(feature = "fake"), feature = "nvml"))]
    return Ok(merge(
      nvml::get_gpus_overview(&self.nvml)?,
      amd_sysfs::get_gpus_overview(&self.cards)?,
    ));

    #[cfg(all(not(feature = "fake"), not(feature = "nvml")))]
    return amd_sysfs::get_gpus_overview(&self.cards);
  }
}

#[cfg(all(not(feature = "fake"), feature = "nvml"))]
fn merge(nvidia: GpusOverview, amd: GpusOverview) -> GpusOverview {
  use yang_model::YangList;

  let driver_version = match (nvidia.driver_version, amd.driver_version) {
    (Some(nv), Some(amd_v)) => Some(format!("{} / {}", nv.0, amd_v.0).into()),
    (v @ Some(_), None) | (None, v @ Some(_)) => v,
    (None, None) => None,
  };

  let mut gpus = nvidia.gpus.children;
  gpus.extend(amd.gpus.children);

  GpusOverview {
    driver_version,
    count: (gpus.len() as u8).into(),
    gpus: YangList { key_name: "pci_address", child_name: "gpu", children: gpus },
  }
}
