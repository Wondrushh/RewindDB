mod cli;
mod consts;
mod loader;

use anyhow::Result;

use crate::cli::start_rewind_db;

fn main() -> Result<()> {
    start_rewind_db()?;
    Ok(())
}
