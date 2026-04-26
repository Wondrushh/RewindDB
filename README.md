# RewindDB

A very simple CLI app for quick database backup and dump loading.

## Description

This utility facilitates quick dumping and loading of database dumps for iterating solutions during development. This app serves mostly as a mean of learning Rust and trying out new patterns, but works.

## Prerequisites
### Postgres
* `pg_dump` and `pg_restore` are required for creating dumps and loading compressed dumps back

## Getting Started

### Installing

#### Build from source
* Clone this repository and build it:
```
cargo build --release
```

* Download from releases (TBD)

### Quick start

* Build the binary from source or download it from the release
* Open up your command line interface and try it:
    * See help and options how to use:
    ```
    rewinddb -h
    A database backup tool for quick development workflow.

    Usage: rewinddb [OPTIONS] <COMMAND>

    Commands:
      dump    Dump a database
      load    Load a database dump back
      clear   Clear all dumps of a database
      config  Start configuration wizard
      help    Print this message or the help of the given subcommand(s)

    Options:
      -s, --system <SYSTEM>  [default: postgres]
      -h, --help             Print help
      -V, --version          Print version
    ```
    * Configurate database connection (⚠️ CAUTION ⚠️: Password are stored in plaintext):
    ```
    rewinddb config
    ```
    * Dump a database:
    ```
    rewinddb dump my_database
    ```
    * Load latest database dump:
    ```
    rewinddb load my_database
    ```
    * Clear all dumps of a particular database:
    ```
    rewinddb clear my_database
    ```
    * Dump a database:
    ```
    rewinddb dump my_database
    ```

## TODOs:
- [ ] TESTS!!!
- [ ] Support for other DBSs (Sqlite, MySQL...)
- [ ] Better command error handling when dumping and loading dumps
- [ ] Implement safer password storing

## Version History

* 0.1
    * Initial Release

## License

This project is licensed under the MIT License - see the LICENSE file for details

