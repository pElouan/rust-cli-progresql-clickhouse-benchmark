//use std::env;
use ureq::post;
mod connect_databases;









fn main() {
    let post_gres_client = connect_databases::test_connect_psg();
    match post_gres_client {
        Ok(_) => println!("Connection successful"), //todo
        
        Err(e) => println!("Connection error (postGresql) : {e}"),
    }

}


























