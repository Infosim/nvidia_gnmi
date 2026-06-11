mod cli_args;
mod gnmi_impl;
mod gpus_overview;
mod model;

use clap::Parser;
use log::{error, warn};
use tonic::{
  Request, Status,
  metadata::errors::ToStrError,
  service::Interceptor,
  transport::{Identity, Server, ServerTlsConfig},
};
use yang_model::gnmi::{ModelData, g_nmi_server::GNmiServer};

use crate::{cli_args::CliArgs, gnmi_impl::GNmiImpl, gpus_overview::GpuSource};

const PORT: u16 = 57400;

#[derive(Clone)]
struct LoginInterceptor {
  username: String,
  password: String,
}

fn on_to_str_error(err: ToStrError) -> Status {
  error!(err:err; "Error while reading login data");
  Status::permission_denied("Login incorrect.")
}

impl Interceptor for LoginInterceptor {
  fn call(&mut self, request: Request<()>) -> Result<Request<()>, Status> {
    let provided_username = request
      .metadata()
      .get("username")
      .ok_or_else(|| Status::permission_denied("Login incorrect."))?
      .to_str()
      .map_err(on_to_str_error)?;

    let provided_password = request
      .metadata()
      .get("password")
      .ok_or_else(|| Status::permission_denied("Login incorrect."))?
      .to_str()
      .map_err(on_to_str_error)?;

    if provided_username == self.username && provided_password == self.password {
      Ok(request)
    } else {
      warn!("Invalid login for user {provided_username}");
      Err(Status::permission_denied("Login incorrect."))
    }
  }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  // Initialize logger
  env_logger::init();

  // Install default crypto provider
  rustls::crypto::aws_lc_rs::default_provider()
    .install_default()
    .expect("Failed to install crypto provider!");

  // Parse CLI arguments
  let CliArgs { username, password, tls_files_folder } = CliArgs::parse();

  // Initialize NVML once for the lifetime of the server
  let gpu_source = std::sync::Arc::new(GpuSource::init()?);

  // Define supported models
  let supported_models = vec![ModelData {
    name: "gpu_gnmi".to_string(),
    organization: "infosim.net".to_string(),
    version: "2026-05-04".to_string(),
  }];

  // Create GNMI server with interceptor
  let service = GNmiServer::with_interceptor(
    GNmiImpl { supported_models, gpu_source },
    LoginInterceptor { username, password },
  );

  // Configure server with or without TLS
  let mut server = Server::builder();

  if let Some(tls_files_folder) = tls_files_folder {
    // Load TLS certificate and key
    let identity = Identity::from_pem(
      std::fs::read_to_string(tls_files_folder.join("server.pem"))?,
      std::fs::read_to_string(tls_files_folder.join("server.key"))?,
    );

    let tls_config = ServerTlsConfig::new().identity(identity);

    server = server.tls_config(tls_config)?;
  };

  // Add service and start server
  server.add_service(service).serve(([0, 0, 0, 0], PORT).into()).await?;

  Ok(())
}
