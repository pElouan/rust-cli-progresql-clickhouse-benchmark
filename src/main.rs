
use std::ops::ControlFlow::Break;

use crate::{handle_times::QueryResults, queries_ch::execute_ch_queries};
mod handle_databases;
mod handle_args;
pub mod conversion_handlers;
pub mod queries_pg;
pub mod queries_ch;
pub mod handle_times;
mod execute_queries;


fn main() {
    let args = handle_args::get_arguments();
    let run_num: u32 = handle_args::get_run_num(args.clone());
    let engine = handle_args::get_engine(args.clone()); // peut être à modif plus tard, en soit c'est fonctionnel mais pas opti
    let mut quervec: Vec<QueryResults> = Vec::new();  // obligatory to ensure display_as_table handles single engine & Both engines at once


    match engine {
        handle_databases::Engine::Postgres => {
            match execute_queries::exec_pg(run_num) { // theoretically, this is useless, but just to be sure
                Ok(res) => {quervec.push(res); handle_times::display_as_table(quervec);},
                Err(_err) => ()
            }

        }
        

        handle_databases::Engine::Clickhouse => {
            match execute_queries::exec_ch(run_num){
                Ok(res) => {quervec.push(res); handle_times::display_as_table(quervec);}
                Err(_err) => ()
            }

        }


        handle_databases::Engine::Both => {
            match execute_queries::exec_pg(run_num) { // theoretically, this is useless, but just to be sure
                Ok(res) => {quervec.push(res); },
                Err(_err) => ()
            }
            match execute_queries::exec_ch(run_num) { // theoretically, this is useless, but just to be sure
                Ok(res) => {quervec.push(res); },
                Err(_err) => ()
            }


            handle_times::display_as_table(quervec);
        }
     }




}
   

