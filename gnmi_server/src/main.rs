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

use crate::gnmi_impl::GNmiImpl;

const PORT: u16 = 57400;

#[derive(Debug, Parser)]
#[command(version, about, long_about=None)]
struct CliArgs {
  #[arg(short, long)]
  username: String,
  #[arg(short, long)]
  password: String,
}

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
  env_logger::init();

  rustls::crypto::aws_lc_rs::default_provider()
    .install_default()
    .expect("Failed to install crypto provider!");

  let CliArgs { username, password } = CliArgs::parse();

  let supported_models = vec![ModelData {
    name: "nvidia_gnmi".to_string(),
    organization: "infosim.net".to_string(),
    version: "0.0.1".to_string(),
  }];

  let service = GNmiServer::with_interceptor(
    GNmiImpl { supported_models },
    LoginInterceptor { username, password },
  );

  let cert = std::fs::read_to_string("tls/server.pem")?;
  let key = std::fs::read_to_string("tls/server.key")?;

  #[cfg(not(feature = "tls"))]
  let mut server = Server::builder();

  #[cfg(feature = "tls")]
  let mut server = {
    let identiy = Identity::from_pem(cert, key);

    let tls_config = ServerTlsConfig::new().identity(identiy);

    Server::builder().tls_config(tls_config)?
  };

  server.add_service(service).serve(([1, 0, 0, 0], PORT).into()).await?;

  Ok(())
}
