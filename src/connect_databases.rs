use postgres::{Client, NoTls};




pub fn connect_psg() -> Result<Client, postgres::Error> {
    let client = Client::connect( "host=localhost port=5432  user=postgres password='bench' dbname='logs'", NoTls);
    match client {
        Ok(c) => Ok(c),
        Err(e) => {
            println!("Connection error (PostgreSQL): {:?}", e);
            Err(e)
        }
    }
}





pub fn connect_clickhouse() -> Result<ureq::Agent, ureq::Error> {
    let agent = ureq::agent();
    agent.get("http://localhost:8123/").call()?;
    Ok(agent)
}




