use std::path::PathBuf;

use clap::{Parser, builder::NonEmptyStringValueParser};

#[derive(Debug, Parser)]
#[command(version, about, long_about=None)]
pub struct CliArgs {
  #[arg(short, long, requires = "password", value_parser = NonEmptyStringValueParser::new())]
  pub username: Option<String>,
  #[arg(short, long, requires = "username", value_parser = NonEmptyStringValueParser::new())]
  pub password: Option<String>,
  #[arg(short, long)]
  pub tls_files_folder: Option<PathBuf>,
  #[arg(short = 'P', long, default_value_t = 57400)]
  pub port: u16,
}
