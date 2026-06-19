use std::fmt;
use clap::{
    ValueEnum,
};

use postgres::{
    Client,
    NoTls,
};

use crate::handle_config::{
    get_ch_conf,
    get_pg_conf,
};

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum Engine {
    Postgres,
    Clickhouse,
    Both,
}

impl fmt::Display for Engine {
    fn fmt(
        &self,
        f: &mut fmt::Formatter,
    ) -> fmt::Result {
        match self {
            Engine::Postgres => write!(f, "Postgres"),
            Engine::Clickhouse => write!(f, "Clickhouse"),
            Engine::Both => write!(f, "Both"),
        }
    }
}

pub fn connect_psg() -> Result<Client, postgres::Error> {
    let params = get_pg_conf();

    Client::connect(&params, NoTls)
}

pub fn connect_clickhouse() -> Result<ureq::Agent, ureq::Error> {
    let agent = ureq::agent();
    let url = get_ch_conf();
    match agent.get(url).call() {
        Ok(_) => Ok(agent),
        Err(e) => {
            println!("Connection error (clickhouse) : {:?}", e);
            Err(e)
        }
    }
}
