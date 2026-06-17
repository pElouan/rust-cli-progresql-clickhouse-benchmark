use std::fs;
use std::fs::*;
use std::io::Write;
use std::path::Path;

use serde::{
    Deserialize,
    Serialize,
};
#[derive(Debug, Serialize, Deserialize)]
struct PgConf {
    host: String,
    port: u32,
    user: String,
    pswd: String,
    dbname: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct ChConf {
    host: String,
    port: u32,
    user: String,
    pswd: String,
}

pub static CONFIG_PG_DIR: &str = "configs/pg_conf.json";
pub static CONFIG_CH_DIR: &str = "configs/ch_conf.json";

pub fn check_config() -> bool {
    let mut config_exists: bool = true;
    let config_dir = Path::new("configs"); // this could eventually be handled via arguments to allow users to move the config folder if needed
    if !config_dir.exists() {
        match fs::create_dir_all(config_dir) {
            Ok(_) => {
                println!("Created the config_dir at {:?}", config_dir);
            }
            Err(e) => println!("Error creating the config directory : {:?}", e),
        }
        config_exists = false;
    }
    if !(Path::new(CONFIG_PG_DIR).exists()) {
        create_config_pg(CONFIG_PG_DIR);
        config_exists = false;
    }
    if !(Path::new(CONFIG_CH_DIR).exists()) {
        create_config_ch(CONFIG_CH_DIR);
        config_exists = false;
    }
    config_exists
}

pub fn get_pg_conf() -> String {
    let json = read_conf(Path::new("pg_conf.json"));
    match serde_json::from_str::<PgConf>(&json) {
        Ok(conf) => format!(
            "host={} port={} user={} password='{}' dbname='{}'",
            conf.host, conf.port, conf.user, conf.pswd, conf.dbname
        ),
        Err(e) => {
            println!("Could not create struct from pg config :  {:?}", e);
            "".to_string()
        }
    }
}

pub fn get_ch_conf() -> String {
    let json = read_conf(Path::new(CONFIG_CH_DIR));
    match serde_json::from_str::<ChConf>(&json) {
        Ok(conf) => format!(
            "http://{}:{}@{}:{}/",
            conf.user, conf.pswd, conf.host, conf.port
        ),
        Err(e) => {
            println!("Could not create struct from ch config :  {:?}", e);
            "".to_string()
        }
    }
}

fn create_config_pg(dir: &str) {
    match serde_json::to_string_pretty(&PgConf {
        host: String::from("xxx"),
        port: 0,
        user: String::from("xxx"),
        pswd: String::from("xxx"),
        dbname: String::from("xxx"),
    }) {
        Ok(json) => match File::create(dir) {
            Ok(mut file) => {
                file.write_all(json.as_bytes())
                    .map_err(|e| println!("Could not write to PostgreSQL config file : {:?}", e))
                    .ok();
            }
            Err(e) => println!("Could not create PostgreSQL config file : {:?}", e),
        },
        Err(e) => println!(
            "Could not create serialize PostgreSQL default config : {:?}",
            e
        ),
    }
}

fn create_config_ch(dir: &str) {
    match serde_json::to_string_pretty(&ChConf {
        host: String::from("xxx"),
        port: 0,
        user: String::from("xxx"),
        pswd: String::from("xxx"),
    }) {
        Ok(json) => match File::create(dir) {
            Ok(mut file) => {
                file.write_all(json.as_bytes())
                    .map_err(|e| println!("Could not write to Clickhouse config file : {:?}", e))
                    .ok();
            }
            Err(e) => println!("Could not create Clickhouse config file : {:?}", e),
        },
        Err(e) => println!(
            "Could not create serialize Clickhouse default config : {:?}",
            e
        ),
    }
}

fn read_conf(dir: &Path) -> String {
    match fs::read_to_string(dir) {
        Ok(r) => r,
        Err(e) => {
            println!("Error reading config file :  {:?}", e);
            "".to_string()
        }
    }
}
