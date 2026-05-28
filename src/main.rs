mod app;
mod lua;
mod render;

use std::path::PathBuf;

use anyhow::Result;

use crate::app::AppConfig;

fn main() -> Result<()> {
    env_logger::init();
    app::run(AppConfig {
        path: PathBuf::from(
            "/home/mdario/Documents/Projects/Personal/hyprland-ricing/background/example_config",
        ),
    })
}
