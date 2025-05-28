use yang_model::YangList;

use crate::{
  gpus_overview::NvidiaSmiResult,
  model::{Gpu, GpusOverview},
};

pub fn get_gpus_overview() -> NvidiaSmiResult<GpusOverview> {
  Ok(GpusOverview {
    driver_version: "535.247.01".into(),
    count: 3.into(),
    gpus: YangList {
      key_name: "pci_bus_id",
      child_name: "gpu",
      children: vec![
        Gpu::sample_rtx_4090("0x21"),
        Gpu::sample_rtx_4000_ada("0xC1"),
        Gpu::sample_rtx_4000_ada("0xE1"),
      ],
    },
  })
}
