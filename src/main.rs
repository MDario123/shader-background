mod app;
mod lua;
mod render;

use anyhow::Result;

fn main() -> Result<()> {
    env_logger::init();
    app::run()
}
