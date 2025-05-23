mod gnmi_impl;
mod model;
mod nvidia_smi;
// mod yang;

/*
mod gnmi_ext {
  #![allow(clippy::all)]
  tonic::include_proto!("gnmi_ext");
}

mod gnmi {
  #![allow(clippy::all)]
  tonic::include_proto!("gnmi");
}
  */

use crate::gnmi_impl::GNmiImpl;
use yang_model::gnmi::{ModelData, g_nmi_server::GNmiServer};

const PORT: u16 = 57400;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let server = GNmiServer::new(GNmiImpl {
    supported_models: vec![ModelData {
      name: "nvidia_gnmi".to_string(),
      organization: "infosim.net".to_string(),
      version: "0.0.1".to_string(),
    }],
  });

  tonic::transport::Server::builder()
    .add_service(server)
    .serve(([0, 0, 0, 0], PORT).into())
    .await?;

  Ok(())
}
