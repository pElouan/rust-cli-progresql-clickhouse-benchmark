use std::fmt;

use clap::ValueEnum;
use postgres::{
    Client,
    NoTls,
};

use crate::handle_config::{
    get_ch_conf,
    get_pg_conf,
};

pub struct ClickhouseClient {
    pub agent: ureq::Agent,
    pub url: String,
}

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

pub fn connect_clickhouse() -> Result<ClickhouseClient, ureq::Error> {
    let url = get_ch_conf();
    let agent = ureq::agent();

    let _ = agent.get(&url).call()?; // returns an ureq::Error if the clickhouse server is down, which prevents the program from running execute_ch_queries
    Ok(ClickhouseClient {
        agent,
        url,
    })
}
