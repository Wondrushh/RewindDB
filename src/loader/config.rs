use crate::{
    consts::*,
    loader::db_management::{DatabaseInteractor, PostgresInteractor},
};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fmt::Display,
    fs::remove_file,
    io::{self, BufReader, prelude::*},
};
use std::{
    fs::{self, File},
    path::PathBuf,
    process::Command,
};

use core::{
    option::Option::{None, Some},
    result::Result,
};

#[derive(Serialize)]
pub enum DatabaseConfiguration {
    Postgres {
        host: String,
        port: u16,
        username: String,
        password: String,
    },
    // Sqlite {
    //     path: String,
    // },
}

impl DatabaseConfiguration {
    pub fn load(dbs: SupportedDBSystem) -> Result<Self, RewindDBConfigError> {
        match dbs {
            SupportedDBSystem::Postgres => (|| {
                let f = File::open(
                    create_config_dir_path()
                        .map_err(|err| RewindDBConfigErrorKind::InvalidConfigFile(err))?
                        .join("postgres.json"),
                )
                .map_err(|err| RewindDBConfigErrorKind::NotFound(err))?;
                let reader = BufReader::new(f);
                let db_int: PostgresInteractor = serde_json::from_reader(reader)
                    .map_err(|err| RewindDBConfigErrorKind::InvalidContent(err))?;

                Ok(Self::Postgres {
                    host: db_int.host,
                    port: db_int.port,
                    username: db_int.username,
                    password: db_int.password,
                })
            })()
            .map_err(|kind| RewindDBConfigError { kind }),
        }
    }
    pub fn save(&self) -> Result<(), RewindDBFileError> {
        match self {
            Self::Postgres {
                host: _,
                port: _,
                username: _,
                password: _,
            } => {
                let dir_path = create_config_dir_path()?.join("postgres.json");

                (|| {
                    let mut f =
                        File::create(dir_path).map_err(|_| RewindDBFileErrorKind::SaveFailed)?;
                    f.write_all(
                        serde_json::to_string(self)
                            .map_err(|_| RewindDBFileErrorKind::SaveFailed)?
                            .as_bytes(),
                    )
                    .map_err(|_| RewindDBFileErrorKind::SaveFailed)?;
                    Ok(())
                })()
                .map_err(|kind| RewindDBFileError { kind })
            }
        }
    }
}

#[non_exhaustive]
#[derive(Debug)]
pub struct RewindDBConfigError {
    pub kind: RewindDBConfigErrorKind,
}

impl Display for RewindDBConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "error loading config!")
    }
}

impl Error for RewindDBConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.kind)
    }
}

#[non_exhaustive]
#[derive(Debug)]
pub struct RewindDBFileError {
    pub kind: RewindDBFileErrorKind,
}

impl Display for RewindDBFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "error loading file for the config!")
    }
}

impl Error for RewindDBFileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.kind)
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum RewindDBConfigErrorKind {
    InvalidContent(serde_json::Error),
    InvalidConfigFile(RewindDBFileError),
    NotFound(io::Error),
}

impl Display for RewindDBConfigErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RewindDBConfigErrorKind::InvalidContent(config_content) => write!(
                f,
                "could not parse config file \n Contents: {}",
                config_content
            ),
            _ => write!(f, "error reading config file"),
        }
    }
}

impl Error for RewindDBConfigErrorKind {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            RewindDBConfigErrorKind::InvalidConfigFile(e) => Some(e),
            RewindDBConfigErrorKind::NotFound(e) => Some(e),
            RewindDBConfigErrorKind::InvalidContent(_) => None,
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum RewindDBFileErrorKind {
    NotFound,
    FailedToCreateDir(io::Error),
    SaveFailed,
}

impl Display for RewindDBFileErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RewindDBFileErrorKind::NotFound => write!(f, "failed to find config file"),
            RewindDBFileErrorKind::FailedToCreateDir(err) => {
                write!(f, "failed on i/o operation: {}", err)
            }
            RewindDBFileErrorKind::SaveFailed => write!(f, "saving of configuration failed"),
        }
    }
}

impl Error for RewindDBFileErrorKind {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::FailedToCreateDir(err) => Some(err),
            _ => None,
        }
    }
}

pub enum SupportedDBSystem {
    Postgres,
}

fn get_config_dir_path() -> Result<PathBuf, RewindDBFileError> {
    (|| {
        Ok(ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
            .ok_or(RewindDBFileErrorKind::NotFound)?
            .config_local_dir()
            .to_path_buf())
    })()
    .map_err(|kind| RewindDBFileError { kind: kind })
}

fn create_config_dir_path() -> Result<PathBuf, RewindDBFileError> {
    let dir_path = get_config_dir_path()?;
    fs::create_dir_all(&dir_path).map_err(|err| RewindDBFileError {
        kind: RewindDBFileErrorKind::FailedToCreateDir(err),
    })?;
    Ok(dir_path)
}
