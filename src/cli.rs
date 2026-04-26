use std::cmp::Reverse;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use dialoguer::{Input, console::Style, theme::ColorfulTheme};

use crate::loader::config::{DatabaseConfiguration, SupportedDBSystem};
use crate::loader::db_management::{DatabaseInteractor, DumpOption};

#[derive(Parser)]
#[command(version, about = "A database backup tool for quick development workflow.", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[arg(short, long, default_value_t=String::from("postgres"))]
    system: String,
}

#[derive(Subcommand)]
enum Command {
    /// Dump a database
    Dump {
        /// Database name to dump
        db_name: String,
        #[arg(long)]
        exclude_table_data: Option<Vec<String>>,
    },
    /// Load a database dump back
    Load {
        /// Database name to load
        db_name: String,
    },
    /// Clear all dumps of a database
    Clear {
        /// clear all dumps of this database
        db_name: String,
    },
    /// Start configuration wizard
    Config,
}

struct AppState {
    cli_theme: ColorfulTheme,
}

pub fn start_rewind_db() -> Result<()> {
    let cli = Cli::parse();
    let state = AppState {
        cli_theme: ColorfulTheme {
            values_style: Style::new().yellow().dim(),
            ..ColorfulTheme::default()
        },
    };
    let selected_db = match cli.system.as_str() {
        "postgres" => SupportedDBSystem::Postgres,
        name => {
            bail!("Database {name} system not supported. Only Postgres works now.");
        }
    };
    let db_conf = match selected_db {
        SupportedDBSystem::Postgres => DatabaseConfiguration::load(SupportedDBSystem::Postgres),
    };

    match &cli.command {
        Command::Config => {
            let config = match selected_db {
                SupportedDBSystem::Postgres => postgres_config(&state)?,
            };
            // let db_int = DatabaseInteractor::from_config(&config);
            config.save()?;
            println!("Configuration saved successfully!");
            Ok(())
        }
        Command::Dump {
            db_name,
            exclude_table_data,
        } => {
            if let Err(_) = db_conf {
                bail!("No valid configuration loaded.")
            };
            let mut dump_options: Vec<DumpOption> = Vec::new();
            if let Some(exclude_table_data) = exclude_table_data {
                for table_name in exclude_table_data {
                    dump_options.push(DumpOption::SkipTable(table_name.to_owned()));
                }
            }
            let db_int = DatabaseInteractor::from_config(&db_conf.unwrap());
            let res = db_int.dump_db(db_name, &dump_options, None)?;
            println!(
                "Dump of '{}' created successfully! Path to dump: {}",
                db_name,
                res.path.to_string_lossy()
            );
            Ok(())
        }
        Command::Load { db_name } => {
            if let Err(_) = db_conf {
                bail!("No valid configuration loaded.")
            }
            let db_int = DatabaseInteractor::from_config(&db_conf.unwrap());
            let mut dumps = db_int.get_dump_metadata(db_name)?;
            dumps.sort_by_key(|d| Reverse(d.created));
            let Some(dump) = dumps.get(0) else {
                bail!("There are no database dumps to be loaded!")
            };
            db_int.load_db(&dump)?;
            println!(
                "Database dump of '{}' loaded successfully! Loaded file from {} UTC.",
                db_name, dump.created
            );
            Ok(())
        }
        Command::Clear { db_name } => {
            let db_int = DatabaseInteractor::from_config(&db_conf.unwrap());
            let dumps = db_int.get_dump_metadata(db_name)?;
            for d in dumps {
                db_int.rm_dump(&d)?
            }
            Ok(())
        }
    }
}

fn postgres_config(state: &AppState) -> Result<DatabaseConfiguration> {
    let theme = &state.cli_theme;
    let interface = Input::with_theme(theme)
        .with_prompt("Set IP address to the Postgres database")
        .default("localhost".parse().unwrap())
        .interact()?;

    let port = Input::with_theme(theme)
        .with_prompt("Set port")
        .default(5432)
        .interact()?;

    let username = Input::with_theme(theme)
        .with_prompt("Set username for connecting to the database")
        .default("postgres".parse().unwrap())
        .interact()?;

    let password = Input::with_theme(theme)
        .with_prompt("Set password for connection to the database")
        .interact()?;

    let config = DatabaseConfiguration::Postgres {
        host: interface,
        port: port,
        username: username,
        password: password,
    };
    Ok(config)
}
