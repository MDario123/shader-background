mod app;
mod render;

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
pub struct AppConfig {
    /// Path to configuration directory.
    pub path: PathBuf,
}

fn main() -> Result<()> {
    let args = AppConfig::parse();
    env_logger::init();
    app::run(args)
}
