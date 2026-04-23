mod cli;
mod consts;
mod loader;
use dialoguer::{FuzzySelect, theme::ColorfulTheme};
use loader::db_management::DatabaseConfiguration;

use crate::loader::db_management::{DatabaseDumpMetadata, DatabaseInteractor, get_data_dir_path};

fn main() {
    // let selections = &[
    //     "Ice Cream",
    //     "Vanilla Cupcake",
    //     "Chocolate Muffin",
    //     "A Pile of sweet, sweet mustard",
    //     "Carrots",
    //     "Peas",
    //     "Pistacio",
    //     "Mustard",
    //     "Cream",
    //     "Banana",
    //     "Chocolate",
    //     "Flakes",
    //     "Corn",
    //     "Cake",
    //     "Tarte",
    //     "Cheddar",
    //     "Vanilla",
    //     "Hazelnut",
    //     "Flour",
    //     "Sugar",
    //     "Salt",
    //     "Potato",
    //     "French Fries",
    //     "Pizza",
    //     "Mousse au chocolat",
    //     "Brown sugar",
    //     "Blueberry",
    //     "Burger",
    // ];
    //
    // let selection = FuzzySelect::with_theme(&ColorfulTheme::default())
    //     .with_prompt("Pick your flavor")
    //     .default(0)
    //     .items(&selections[..])
    //     .interact()
    //     .unwrap();
    //
    // println!("Enjoy your {}!", selections[selection]);
    let conf = DatabaseConfiguration::Postgres {
        host: String::from("localhost"),
        port: 5432,
        username: String::from("db_operator"),
        password: String::from("prd"),
    };
    let db_int = DatabaseInteractor::from_config(conf);
    // db_int.dump_db("zeta_iem", &[], Some("zeta_iem"));
    let db_data = DatabaseDumpMetadata {
        name: String::from("zeta_iem"),
        path: get_data_dir_path()
            .expect("Failed to get path to db")
            .join("zeta_iem")
            .join("zeta_iem.dump"),
    };
    db_int.load_db(&db_data).expect("Failed to load db");
}
