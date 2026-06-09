
use crate::{handle_times::QueryResults, queries_ch::execute_ch_queries};
mod handle_databases;
mod handle_args;
pub mod conversion_handlers;
pub mod queries_pg;
pub mod queries_ch;
pub mod handle_times;



fn main() {
    let args = handle_args::get_arguments();
    let run_num: u32 = handle_args::get_run_num(args.clone());
    let engine = handle_args::get_engine(args.clone()); // peut être à modif plus tard, en soit c'est fonctionnel mais pas opti



    match engine {
        handle_databases::Engine::Postgres => {let postgres_client: Result<postgres::Client, postgres::Error> = handle_databases::connect_psg();
            match postgres_client {
                Ok(mut client) => {
                    let queriesresult = queries_pg::execute_pg_queries(&mut client, run_num, handle_databases::Engine::Postgres);
                    let mut quervec: Vec<QueryResults> = Vec::new(); quervec.push(queriesresult); // obligatory to ensure display_as_table handles single engine & Both engines at once
                    handle_times::display_as_table(quervec)



                }

                Err(err) => println!("Connection error (PostgreSQL): {:?}", err),
            }


        }
        
        handle_databases::Engine::Clickhouse => {let clickhouse_agent = handle_databases::connect_clickhouse();
            match clickhouse_agent {
                Ok(mut agent) => {
                    let queriesresult = execute_ch_queries(&mut agent, run_num, handle_databases::Engine::Clickhouse);
                    let mut quervec: Vec<QueryResults> = Vec::new(); quervec.push(queriesresult); // obligatory to ensure display_as_table handles single engine & Both engines at once
                    handle_times::display_as_table(quervec)

                }
                

                Err(err) => println!("Connection error (Clickhouse) : {:?}", err)

            }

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


