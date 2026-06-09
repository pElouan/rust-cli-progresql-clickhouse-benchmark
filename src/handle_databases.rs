use postgres::{Client, NoTls};
use std::fmt;

#[derive(Debug)]
pub enum Engine {
    Postgres,
    Clickhouse,
    Both,
}

impl fmt::Display for Engine { 
    fn fmt(&self, f: &mut fmt::Formatter<>) -> fmt::Result {
        match self {
            Engine::Postgres => write!(f, "Postgres"),
            Engine::Clickhouse => write!(f, "Clickhouse"),
            Engine::Both => write!(f, "Both"),
        }
    }
}









pub fn connect_psg() -> Result<Client, postgres::Error> {
    let client = Client::connect( "host=localhost port=5432  user=postgres password='bench' dbname='logs'", NoTls);
    match client {
        Ok(c) => Ok(c),
        Err(e) => Err(e)
    }
}





pub fn connect_clickhouse() -> Result<ureq::Agent, ureq::Error> {
    let agent = ureq::agent();
    // match agent.get("http://localhost:8123/").call()
    match agent.post("http://localhost:8123/").send("show databases")
    {
        Ok(text) => {println!("{:?}", text); Ok(agent)},
        Err(e) => {println!("Connection error (clickhouse) : {:?}", e);
        Err(e)}
    }
}




