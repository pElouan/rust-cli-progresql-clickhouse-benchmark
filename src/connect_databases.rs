use postgres::{Client, NoTls};
use ureq::{agent, get, post};



pub fn connect_psg() -> Result<Client, postgres::Error> {
    let client = Client::connect( "host=localhost port=5432  user=postgres password='bench'", NoTls)?;
    Ok(client)
}
pub fn connect_clickhouse() -> Result<ureq::Agent, ureq::Error> {
    let agent = ureq::agent();
    agent.get("http://localhost:8123/").call()?;
    Ok(agent)
}




