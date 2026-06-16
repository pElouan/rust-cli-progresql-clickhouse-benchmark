use postgres::{Client, NoTls};
use std::fmt;
use crate::handle_config::{get_pg, get_ch};

#[derive(Debug)]
pub enum Engine {
    Postgres,
    Clickhouse,
    Both,
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Engine::Postgres => write!(f, "Postgres"),
            Engine::Clickhouse => write!(f, "Clickhouse"),
            Engine::Both => write!(f, "Both"),
        }
    }
}

pub fn connect_psg() -> Result<Client, postgres::Error> {
    let params = get_pg();
    let client = Client::connect(
        &params,
        NoTls,
    );
    client
}




pub fn connect_clickhouse() -> Result<ureq::Agent, ureq::Error> {
    let agent = ureq::agent();
    let url = get_ch();
    match agent.get(url).call() {
        Ok(_) => Ok(agent),
        Err(e) => {
            println!("Connection error (clickhouse) : {:?}", e);
            Err(e)
        }
    }
}
