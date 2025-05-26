mod gnmi_impl;
mod model;
mod nvidia_smi;

use clap::Parser;
use tonic::{Request, Status, service::Interceptor, transport::Server};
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

impl Interceptor for LoginInterceptor {
  fn call(&mut self, request: Request<()>) -> Result<Request<()>, Status> {
    let provided_username = request
      .metadata()
      .get("username")
      .ok_or_else(|| Status::permission_denied("Login incorrect."))?
      .to_str()
      .map_err(|_err| Status::permission_denied("Login incorrect"))?;

    let provided_password = request
      .metadata()
      .get("password")
      .ok_or_else(|| Status::permission_denied("Login incorrect."))?
      .to_str()
      .map_err(|_err| Status::permission_denied("Login incorrect."))?;

    if provided_username == &self.username && provided_password == self.password {
      Ok(request)
    } else {
      Err(Status::permission_denied("Login incorrect."))
    }
  }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let CliArgs { username, password } = CliArgs::parse();

  let supported_models = vec![ModelData {
    name: "nvidia_gnmi".to_string(),
    organization: "infosim.net".to_string(),
    version: "0.0.1".to_string(),
  }];

  let server = GNmiServer::with_interceptor(GNmiImpl { supported_models }, LoginInterceptor { username, password });

  Server::builder().add_service(server).serve(([0, 0, 0, 0], PORT).into()).await?;

  Ok(())
}
