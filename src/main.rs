use ureq::post;
use std::{process::id, time::{Duration, Instant}};
use crate::{display_time::Query_results, handle_databases::Engine::*};
mod handle_databases;
mod handle_args;
pub mod conversion_handlers;
pub mod queries_pg;
mod display_time;


fn main() {
    let args = handle_args::get_arguments();
    let run_num: u32 = handle_args::get_run_num(args.clone());
    let engine = handle_args::get_engine(args.clone()); // peut être à modif plus tard, en soit c'est fonctionnel mais pas opti



    match engine {
        handle_databases::Engine::Postgres => {let postgres_client: Result<postgres::Client, postgres::Error> = handle_databases::connect_psg();
            match postgres_client {
                Ok(mut client) => {
                    let queriesresult = queries_pg::execute_queries(&mut client, run_num, engine);
                    let mut quervec: Vec<Query_results> = Vec::new(); quervec.push(queriesresult); // obligatory to ensure display_as_table handles single engine & Both engines at once
                    display_time::display_as_table(quervec)



                }

                Err(_err) => eprintln!("this quite literally cannot run but idk how to do it otherwise"),
            }


        }
        
        handle_databases::Engine::Clickhouse => {let clickhouse_client = handle_databases::connect_clickhouse();
            println!("Connected to Clickhouse!"); //todo

        }


        handle_databases::Engine::Both => {
            let postgres_client: Result<postgres::Client, postgres::Error> = handle_databases::connect_psg();
            if postgres_client.is_ok() {
                let clickhouse_client = handle_databases::connect_clickhouse();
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


