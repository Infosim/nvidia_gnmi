use gnmi_server::serve;

use crate::nvidia_gpu_gnmi_server::NvidiaGpuGnmiServer;

mod gpus_overview;
mod model;
mod nvidia_gpu_gnmi_server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> { serve(NvidiaGpuGnmiServer).await }
