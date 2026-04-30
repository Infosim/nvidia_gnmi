use yang_model::YangList;

use crate::{
  gpus_overview::result::GpuError,
  model::{Gpu, GpusOverview},
};

pub fn get_gpus_overview() -> Result<GpusOverview, GpuError> {
  Ok(GpusOverview {
    driver_version: "535.247.01".into(),
    count: 2.into(),
    gpus: YangList {
      key_name: "pci_bus_id",
      child_name: "gpu",
      children: vec![Gpu::sample_rtx_4090("0x21"), Gpu::sample_rtx_4000_ada("0xC1")],
    },
  })
}
