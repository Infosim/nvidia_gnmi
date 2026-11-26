use std::path::PathBuf;

use clap::{Parser, builder::NonEmptyStringValueParser};

#[derive(Debug, Parser)]
#[command(version, about, long_about=None)]
pub struct CliArgs {
  #[arg(
    short,
    long,
    env = "GNMI_USERNAME",
    hide_env_values = true,
    requires = "password",
    value_parser = NonEmptyStringValueParser::new()
  )]
  pub username: Option<String>,
  #[arg(
    short,
    long,
    env = "GNMI_PASSWORD",
    hide_env_values = true,
    requires = "username",
    value_parser = NonEmptyStringValueParser::new()
  )]
  pub password: Option<String>,
  #[arg(short, long, env = "GNMI_TLS_FOLDER")]
  pub tls_files_folder: Option<PathBuf>,
  #[arg(short = 'P', long, default_value_t = 57400)]
  pub port: u16,
}
