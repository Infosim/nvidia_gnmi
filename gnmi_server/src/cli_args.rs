use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about, long_about=None)]
pub struct CliArgs {
  #[arg(short, long)]
  pub username: String,
  #[arg(short, long)]
  pub password: String,
  #[arg(short, long)]
  pub tls_files_folder: Option<PathBuf>,
}
