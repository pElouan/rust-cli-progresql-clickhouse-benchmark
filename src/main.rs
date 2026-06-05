use ureq::post;
use std::{process::id, time::{Duration, Instant}};

use crate::queries::Engine::Clickhouse;
mod connect_databases;
mod handle_args;
pub mod parse_u32_handler;
pub mod queries;



fn main() {
    let args = handle_args::get_arguments();
    let run_num: u32 = handle_args::get_run_num(args.clone());
    let engine = handle_args::get_engine(args.clone()); // peut être à modif plus tard, en soit c'est fonctionnel mais pas opti



    match engine {
        queries::Engine::Postgres => {let postgres_client: Result<postgres::Client, postgres::Error> = connect_databases::connect_psg();
            println!("Connected to PostgreSQL!"); //todo
        }
        
        queries::Engine::Clickhouse => {let clickhouse_client = connect_databases::connect_clickhouse();
            println!("Connected to Clickhouse!"); //todo

        }


        queries::Engine::Both => {
            let postgres_client: Result<postgres::Client, postgres::Error> = connect_databases::connect_psg();
            if postgres_client.is_ok() {
                let clickhouse_client = connect_databases::connect_clickhouse();
                if clickhouse_client.is_ok() {
                    println!("Successfully connected to both databases!"); 
                     // todo
                  } else {
                      println!("Connection error (Clickhouse): {:?}", clickhouse_client.err());
                 }
            }
            else {
             println!("Connection error (PostgreSQL): {:?}", postgres_client.err());
            }
        }
     }




}
   
   


    // match postgres_client {
    //     Ok(mut client) => {
    //         let timer= Instant::now();
    //         match client.query("select * from logs where id=&1;", &[]) {
    //             Ok(rows) => println!("Query result: {:?}", rows),
    //             Err(err) => eprintln!("Query error: {:?}", err),
    //         }
    //         let elapsed = timer.elapsed();
    //         println!("Query time: {:?}", elapsed);
    //     }
    //     Err(err) => eprintln!("Connection error (PostgreSQL): {:?}", err),
    // }


// reminder, may be useful later ^


