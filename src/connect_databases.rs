use postgres::{Client, NoTls};


pub fn test_connect_psg() -> Result<Client, postgres::Error> {
    let client = Client::connect( "host=localhost port=5432  user=postgres password='bench'", NoTls)?;
    Ok(client)
}
