use postgres::{Client, NoTls};
use ureq::{agent, get, post};
#[derive(Debug)]
pub enum Engine {
    Postgres,
    Clickhouse,
    Both,
}




pub fn query_server<T>(client:T, nb:Option<u32>)  { // temporary, must fix later using traits & structs
    let mut run_num: u32 = 5;
    if let Some(n) = nb {
    run_num = n;
}

    






}
