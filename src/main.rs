//use std::env;
mod connect_databases;









fn main() {
    let postgres_client: Result<postgres::Client, postgres::Error> = connect_databases::connect_psg();

   if postgres_client.is_ok() {
        let clickhouse_client = connect_databases::connect_clickhouse();
        if clickhouse_client.is_ok() {
            println!("Successfully connected to both databases!"); //todo




        } else {
            println!("Connection error (Clickhouse): {:?}", clickhouse_client.err());
        }
    }
     else {
        println!("Connection error (PostgreSQL): {:?}", postgres_client.err());
    }


}
   
   
   
   
    // match postgres_client {
    //     Ok(_) => let mut clickhouse_client = connect_databases::connect_clickhouse();
    //         match clickhouse_client {
    //         Ok(_) => println!("Successfully connected to both databases!"),
    //         Err(e) => println!("Connection error (clickhouse) : {e}"),
    //     },

    //     Err(e) => println!("Connection error (postGresql) : {e}"),
    // }




























