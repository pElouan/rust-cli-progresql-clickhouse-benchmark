use postgres::{Client, NoTls};
use ureq::{agent, get, post};
#[derive(Debug)]
pub enum Engine {
    Postgres,
    Clickhouse,
    Both,
}




pub fn query_server<T>(client:T, nb:u32)  { // temporary, must fix later using traits & structs
    
    
    for i in 0..nb{

        //todo

    }



}











