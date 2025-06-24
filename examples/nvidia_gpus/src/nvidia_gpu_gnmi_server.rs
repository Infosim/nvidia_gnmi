use gnmi_server::GnmiService;
use yang_model::gnmi::ModelData;

use crate::{
  gpus_overview::{NvidiaSmiError, NvidiaSmiResult, get_gpus_overview},
  model::GpusOverview,
};

pub struct NvidiaGpuGnmiServer;

impl GnmiService<GpusOverview, NvidiaSmiError> for NvidiaGpuGnmiServer {
  fn supported_models() -> Vec<ModelData> {
    vec![ModelData {
      name: "nvidia_gnmi".to_string(),
      organization: "infosim.net".to_string(),
      version: "0.0.1".to_string(),
    }]
  }

  fn self_get_data(&self) -> NvidiaSmiResult<GpusOverview> { get_gpus_overview() }
}
