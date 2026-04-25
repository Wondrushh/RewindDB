mod cli;
mod consts;
mod loader;

use anyhow::Result;

use crate::{
    cli::start_rewind_db,
    // loader::db_management::{DatabaseDumpMetadata, DatabaseInteractor, get_data_dir_path},
};

fn main() -> Result<()> {
    start_rewind_db()?;
    Ok(())
    // let conf = DatabaseConfiguration::Postgres {
    //     host: String::from("localhost"),
    //     port: 5432,
    //     username: String::from("db_operator"),
    //     password: String::from("prd"),
    // };
    // let db_int = DatabaseInteractor::from_config(conf);
    // let db_data = DatabaseDumpMetadata {
    //     name: String::from("zeta_iem"),
    //     path: get_data_dir_path()
    //         .expect("Failed to get path to db")
    //         .join("zeta_iem")
    //         .join("zeta_iem.dump"),
    // };
    // db_int.load_db(&db_data).expect("Failed to load db");
}
