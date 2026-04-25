use super::config::DatabaseConfiguration;
use super::config::RewindDBConfigError;
use crate::consts::*;
use core::{
    option::Option::{None, Some},
    result::Result,
};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::io;
use std::process::ExitStatus;
use std::{error::Error, fmt::Display, fs::remove_file, io::prelude::*};
use std::{
    fs::{self, File},
    path::PathBuf,
    process::Command,
};
use time::OffsetDateTime;
use time::UtcDateTime;
use time::format_description::well_known::Rfc3339;

#[derive(Debug)]
pub struct RewindDBError {
    kind: RewindDBErrorKind,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum RewindDBErrorKind {
    ConfigError(RewindDBConfigError),
    LoadFailed(io::Error),
    DumpFailed(io::Error),
    FileOperationFailed(io::Error),
    DumpFilePathErrror,
}

impl Error for RewindDBError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.kind {
            RewindDBErrorKind::ConfigError(err) => Some(err),
            RewindDBErrorKind::DumpFailed(err) => Some(err),
            RewindDBErrorKind::LoadFailed(err) => Some(err),
            RewindDBErrorKind::FileOperationFailed(err) => Some(err),
            RewindDBErrorKind::DumpFilePathErrror => None,
        }
    }
}

impl Display for RewindDBError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            RewindDBErrorKind::DumpFilePathErrror => {
                write!(f, "couldn't create/find path for dump")
            }
            _ => write!(f, "error in rewinding backend"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PostgresInteractor {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

// pub struct SqLiteInteractor {
//     path: String,
// }

// impl SqLiteInteractor {
//     fn dump_db(&self, db_name: &str, options: &[DumpOption], file_name: Option<&str>) {
//         todo!();
//     }
// }

impl PostgresInteractor {
    fn dump_db(
        &self,
        db_name: &str,
        options: &[DumpOption],
        file_name: Option<&str>,
    ) -> Result<DatabaseDumpMetadata, RewindDBError> {
        let mut opt_args: Vec<&str> = Vec::new();
        for opt in options {
            match opt {
                DumpOption::SkipTable(str) => {
                    opt_args.extend(["--exclude-table-data", str]);
                }
            }
        }
        let (path, when) = create_dump_file_path(db_name, file_name, "dump")?;
        (|| {
            let out = Command::new("pg_dump")
                .arg("-h")
                .arg(&self.host)
                .arg("-p")
                .arg(self.port.to_string())
                .arg("-U")
                .arg(&self.username)
                .env("PGPASSWORD", &self.password)
                .args(opt_args)
                .arg("-Fc")
                .arg("-d")
                .arg(db_name)
                .output()
                .map_err(|err| RewindDBErrorKind::DumpFailed(err))?;
            let mut file = File::create(&path).map_err(|err| RewindDBErrorKind::DumpFailed(err))?;
            file.write_all(&out.stdout)
                .map_err(|err| RewindDBErrorKind::DumpFailed(err))?;
            Ok(DatabaseDumpMetadata {
                name: db_name.to_owned(),
                path: path,
                created: when,
            })
        })()
        .map_err(|kind| RewindDBError { kind })
    }
    pub fn load_db(&self, dump_data: &DatabaseDumpMetadata) -> Result<(), RewindDBError> {
        // println!("Path: {}", dump_data.path.to_str().unwrap());
        Command::new("pg_restore")
            .arg("--clean")
            .arg("--if-exists")
            .arg("-h")
            .arg(&self.host)
            .arg("-p")
            .arg(self.port.to_string())
            .arg("-U")
            .arg(&self.username)
            .env("PGPASSWORD", &self.password)
            .arg("-d")
            .arg(&dump_data.name)
            .arg(dump_data.path.to_str().unwrap())
            .spawn()
            .map_err(|err| RewindDBError {
                kind: RewindDBErrorKind::LoadFailed(err),
            })?;
        Ok(())
    }
    pub fn rm_dump(&self, dump_data: &DatabaseDumpMetadata) -> Result<(), RewindDBError> {
        remove_file(&dump_data.path).map_err(|err| RewindDBError {
            kind: RewindDBErrorKind::FileOperationFailed(err),
        })?;
        Ok(())
    }
    pub fn get_dump_metadata(
        &self,
        db_name: &str,
    ) -> Result<Vec<DatabaseDumpMetadata>, RewindDBError> {
        let dir_content =
            fs::read_dir(get_data_dir_path()?.join(db_name)).map_err(|err| RewindDBError {
                kind: RewindDBErrorKind::LoadFailed(err),
            })?;
        let mut res: Vec<DatabaseDumpMetadata> = Vec::new();
        for entry in dir_content {
            let entry = entry.map_err(|err| RewindDBError {
                kind: RewindDBErrorKind::LoadFailed(err),
            })?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            };
            let Some(file_name) = path.file_name().unwrap().to_str() else {
                continue;
            };
            let Some((file_name, _)) = file_name.split_once(".") else {
                continue;
            };
            let Some((_, created)) = file_name.split_once("__") else {
                continue;
            };
            let created = UtcDateTime::parse(created, &Rfc3339).map_err(|_| RewindDBError {
                kind: RewindDBErrorKind::DumpFilePathErrror,
            })?;
            res.push(DatabaseDumpMetadata {
                name: db_name.to_owned(),
                path: entry.path(),
                created,
            });
        }
        return Ok(res);
    }
}

pub enum DatabaseInteractor {
    Postgres(PostgresInteractor),
    // SqLite(SqLiteInteractor),
}

impl DatabaseInteractor {
    pub fn from_config(config: &DatabaseConfiguration) -> Self {
        match config {
            DatabaseConfiguration::Postgres {
                host,
                port,
                username,
                password,
            } => Self::Postgres(PostgresInteractor {
                host: host.to_string(),
                port: *port,
                username: username.to_string(),
                password: password.to_string(),
            }),
            // DatabaseConfiguration::Sqlite { path } => Self::SqLite(SqLiteInteractor { path }),
        }
    }
    pub fn dump_db(
        &self,
        db_name: &str,
        options: &[DumpOption],
        file_name: Option<&str>,
    ) -> Result<DatabaseDumpMetadata, RewindDBError> {
        match self {
            DatabaseInteractor::Postgres(pg) => pg.dump_db(db_name, options, file_name),
            // DatabaseInteractor::SqLite(sqlite) => //sqlite.dump_db(db_name, options, file_name),
        }
    }
    pub fn load_db(&self, dump_data: &DatabaseDumpMetadata) -> Result<(), RewindDBError> {
        match self {
            DatabaseInteractor::Postgres(pg) => pg.load_db(dump_data),
            // DatabaseInteractor::SqLite(sqlite) => //sqlite.dump_db(db_name, options, file_name),
        }
    }
    pub fn rm_dump(&self, dump_data: &DatabaseDumpMetadata) -> Result<(), RewindDBError> {
        match self {
            DatabaseInteractor::Postgres(pg) => pg.rm_dump(dump_data),
            // DatabaseInteractor::SqLite(sqlite) => //sqlite.dump_db(db_name, options, file_name),
        }
    }
    pub fn get_dump_metadata(
        &self,
        db_name: &str,
    ) -> Result<Vec<DatabaseDumpMetadata>, RewindDBError> {
        match self {
            DatabaseInteractor::Postgres(pg) => pg.get_dump_metadata(db_name),
        }
    }
}

#[derive(Debug)]
pub struct DatabaseDumpMetadata {
    pub name: String,
    pub path: PathBuf,
    pub created: UtcDateTime,
}

pub enum DumpOption {
    SkipTable(String),
}

// Remove pub after tests
pub fn get_data_dir_path() -> Result<PathBuf, RewindDBError> {
    Ok(ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
        .ok_or(RewindDBError {
            kind: RewindDBErrorKind::DumpFilePathErrror,
        })?
        .data_local_dir()
        .to_path_buf())
}

fn create_dump_file_path(
    db_name: &str,
    file_name: Option<&str>,
    file_format: &str,
) -> Result<(PathBuf, UtcDateTime), RewindDBError> {
    let now = UtcDateTime::now().replace_nanosecond(0).unwrap();
    let iso = now.format(&Rfc3339).unwrap();
    let final_file_name = match file_name {
        Some(name) => &format!("{name}.{file_format}"),
        None => &format!("{db_name}__{iso}.{file_format}"),
    };
    (|| {
        let data_dir_path = get_data_dir_path()
            .map_err(|_| RewindDBErrorKind::DumpFilePathErrror)?
            .join(db_name);
        fs::create_dir_all(&data_dir_path).map_err(|_| RewindDBErrorKind::DumpFilePathErrror)?;
        Ok((data_dir_path.join(final_file_name), now))
    })()
    .map_err(|kind| RewindDBError { kind })
}

#[cfg(test)]
mod tests {
    use core::result::Result;
    use std::fs::remove_file;

    use super::*;

    fn get_postgres_interactor_fixture() -> DatabaseInteractor {
        let config = DatabaseConfiguration::Postgres {
            host: String::from("localhost"),
            port: 5432,
            username: String::from("db_operator"),
            password: String::from("prd"),
        };
        DatabaseInteractor::from_config(&config)
    }

    #[test]
    fn test_postgres_config_factory() -> Result<(), String> {
        _ = get_postgres_interactor_fixture();
        Ok(())
    }

    #[test]
    fn test_postgres_dump_db() {
        let db_interactor = get_postgres_interactor_fixture();
        db_interactor.dump_db("rust_test", &[], Some("testovaci_jmeno"));
        let path_to_file =
            create_dump_file_path("rust_test", Some("testovaci_jmeno"), "dump").unwrap();
        assert!(path_to_file.exists());
        let mut file_content = String::new();
        File::open(&path_to_file)
            .unwrap()
            .read_to_string(&mut file_content)
            .unwrap();
        // assert!(!file_content.is_empty());
        remove_file(&path_to_file).unwrap();
    }
}
