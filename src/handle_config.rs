use serde::{Deserialize, Serialize};
use std::fmt::format;
use std::fs;
use std::fs::*;
use std::io::Write;
use std::path::{Path, PathBuf};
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

pub fn check_config() -> bool {
    let config_dir = Path::new("configs"); // this could eventually be handled via arguments to allow users to move the config folder if needed
    let config_pg_dir = Path::new("configs/pg_conf.json");
    let config_ch_dir = Path::new("configs/ch_conf.json");
    if !config_dir.exists() {
        match fs::create_dir_all(config_dir) {
            Ok(_) => {
                println!("Created the config_dir at {:?}", config_dir);
                create_config_ch(config_dir);
                create_config_pg(config_dir);
            }
            Err(e) => println!("Error creating the config directory : {:?}", e),
        }
        return false;
    }
    if !config_pg_dir.exists() {
        create_config_pg(config_dir);
        return false;
    }
    if !config_ch_dir.exists() {
        create_config_ch(config_dir);
        return false;
    }
    true
}

pub fn get_pg() -> String {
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

pub fn get_ch() -> String {
    let json = read_conf(Path::new("ch_conf.json"));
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

fn create_config_pg(dir: &Path) {
    let mut path = PathBuf::from(dir);
    path.push("pg_conf.json");
    match serde_json::to_string_pretty(&PgConf {
        host: String::from("xxx"),
        port: 0,
        user: String::from("xxx"),
        pswd: String::from("xxx"),
        dbname: String::from("xxx"),
    }) {
        Ok(json) => match File::create(path) {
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

fn create_config_ch(dir: &Path) {
    let mut path = PathBuf::from(dir);
    path.push("ch_conf.json");
    match serde_json::to_string_pretty(&ChConf {
        host: String::from("xxx"),
        port: 0,
        user: String::from("xxx"),
        pswd: String::from("xxx"),
    }) {
        Ok(json) => match File::create(path) {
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
    let mut path = PathBuf::from("configs/");
    path.push(dir);
    match fs::read_to_string(path) {
        Ok(r) => r,
        Err(e) => {
            println!("Error reading config file :  {:?}", e);
            "".to_string()
        }
    }
}
