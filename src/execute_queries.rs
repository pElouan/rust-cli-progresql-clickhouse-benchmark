use postgres::Error;

use crate::{queries_ch, conversion_handlers, queries_pg, handle_databases, handle_times::*};


pub fn exec_pg(run_num:u32) -> Result<QueryResults, Error> {

    let postgres_client: Result<postgres::Client, postgres::Error> = handle_databases::connect_psg();
            match postgres_client {
                Ok(mut client) => {
                    let queriesresult = queries_pg::execute_pg_queries(&mut client, run_num, handle_databases::Engine::Postgres);
                    Ok(queriesresult)



                }

                Err(err) => {println!("Connection error (PostgreSQL): {:?}", err); Err(err)},
            }
}

pub fn exec_ch(run_num:u32) -> Result<QueryResults, ureq::Error> {
    let clickhouse_agent = handle_databases::connect_clickhouse();
            match clickhouse_agent {
                Ok(mut agent) => {
                    let queriesresult = queries_ch::execute_ch_queries(&mut agent, run_num, handle_databases::Engine::Clickhouse);
                    Ok(queriesresult)
                }

                Err(err) => {println!("Connection error (Clickhouse) : {:?}", err); Err(err)},

            }
            
}

