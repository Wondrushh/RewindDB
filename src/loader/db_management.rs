use crate::consts::*;
use core::{
    option::Option::{None, Some},
    result::Result,
};
use directories::ProjectDirs;
use std::{fs::remove_file, io::prelude::*};
use std::{
    fs::{self, File},
    path::PathBuf,
    process::Command,
};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

#[derive(Debug)]
pub enum RewindDBError {
    NotFound,
    FailedToCreateDumpFile,
    DumpCommandFailed,
    MissingPath,
    FailedToLoadDump,
}

pub struct PostgresInteractor {
    host: String,
    port: u16,
    username: String,
    password: String,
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
    ) -> Result<(), RewindDBError> {
        let mut opt_args: Vec<&str> = Vec::new();
        for opt in options {
            match opt {
                DumpOption::SkipTable(str) => {
                    opt_args.extend(["--exclude-table-data", str]);
                }
            }
        }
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
            .map_err(|_| RewindDBError::DumpCommandFailed)?;
        let path = create_file_path(db_name, file_name, "dump")?;
        let mut file = File::create(path).map_err(|_| RewindDBError::FailedToCreateDumpFile)?;
        file.write_all(&out.stdout)
            .map_err(|_| RewindDBError::FailedToCreateDumpFile)?;
        Ok(())
    }
    pub fn load_db(&self, dump_data: &DatabaseDumpMetadata) -> Result<(), RewindDBError> {
        println!("Path: {}", dump_data.path.to_str().unwrap());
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
            .map_err(|_| RewindDBError::FailedToLoadDump)?;
        Ok(())
    }
    pub fn rm_dump(&self, dump_data: &DatabaseDumpMetadata) -> Result<(), RewindDBError> {
        remove_file(&dump_data.path).map_err(|_| RewindDBError::NotFound)?;
        Ok(())
    }
}

pub enum DatabaseInteractor {
    Postgres(PostgresInteractor),
    // SqLite(SqLiteInteractor),
}

impl DatabaseInteractor {
    pub fn from_config(config: DatabaseConfiguration) -> Self {
        match config {
            DatabaseConfiguration::Postgres {
                host,
                port,
                username,
                password,
            } => Self::Postgres(PostgresInteractor {
                host,
                port,
                username,
                password,
            }),
            // DatabaseConfiguration::Sqlite { path } => Self::SqLite(SqLiteInteractor { path }),
        }
    }
    pub fn dump_db(&self, db_name: &str, options: &[DumpOption], file_name: Option<&str>) {
        match self {
            DatabaseInteractor::Postgres(pg) => pg.dump_db(db_name, options, file_name),
            // DatabaseInteractor::SqLite(sqlite) => //sqlite.dump_db(db_name, options, file_name),
        };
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
}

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

pub struct DatabaseDumpMetadata {
    pub name: String,
    pub path: PathBuf,
}

pub enum DumpOption {
    SkipTable(String),
}

// Remove pub after tests
pub fn get_data_dir_path() -> Result<PathBuf, RewindDBError> {
    Ok(ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
        .ok_or_else(|| RewindDBError::NotFound)?
        .data_local_dir()
        .to_path_buf())
}

fn create_file_path(
    db_name: &str,
    file_name: Option<&str>,
    file_format: &str,
) -> Result<PathBuf, RewindDBError> {
    let final_file_name = match file_name {
        Some(name) => &format!("{name}.{file_format}"),
        None => {
            let now = OffsetDateTime::now_utc().replace_nanosecond(0).unwrap();
            let iso = now.format(&Rfc3339).unwrap();
            &format!("{db_name}__{iso}.{file_format}")
        }
    };
    let data_dir_path = get_data_dir_path()?.join(db_name);
    fs::create_dir_all(&data_dir_path).map_err(|_| RewindDBError::NotFound)?;
    Ok(data_dir_path.join(final_file_name))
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
        DatabaseInteractor::from_config(config)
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
        let path_to_file = create_file_path("rust_test", Some("testovaci_jmeno"), "dump").unwrap();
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
