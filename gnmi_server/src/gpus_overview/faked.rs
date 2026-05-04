use yang_model::YangList;

use crate::{
  gpus_overview::result::GpuError,
  model::{Gpu, GpusOverview},
};

const FAKE_DRIVER_VERSION: &str = "535.247.01";

pub fn get_gpus_overview() -> Result<GpusOverview, GpuError> {
  Ok(GpusOverview {
    driver_version: Some(FAKE_DRIVER_VERSION.into()),
    count: 2.into(),
    gpus: YangList {
      key_name: "pci_address",
      child_name: "gpu",
      children: vec![Gpu::sample_rtx_4090(0, 0x21, 0, 0), Gpu::sample_rtx_4000_ada(0, 0xc1, 0, 0)],
    },
  })
}
