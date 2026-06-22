use crate::handle_results::QueryResults;
pub mod conversion_handlers;
mod handle_args;
pub mod handle_config;
mod handle_databases;
pub mod handle_queries;
pub mod handle_results;
pub mod handle_times;
pub mod queries_ch;
pub mod queries_pg;

fn main() {
    if !handle_config::check_config() {
        println!("\nCreated the default config files. Please set-them up then run again.");
        return;
    }

    let run_num: u32 = handle_args::get_run_num();
    let engine = handle_args::get_engine();
    let mut quervec: Vec<QueryResults> = Vec::new();
    match engine {
        handle_databases::Engine::Postgres => {
            match handle_queries::exec_pg(run_num) {
                // theoretically, this is useless, but just to be sure
                Ok(res) => {
                    quervec.extend(res);
                    handle_results::display_as_table(quervec.clone());
                    let _ = handle_results::write_to_csv(quervec, &handle_results::get_file_name());
                }
                Err(err) => println!("Connection error (PostgreSQL): {err:?}"),
            }
        }

        handle_databases::Engine::Clickhouse => match handle_queries::exec_ch(run_num) {
            Ok(res) => {
                quervec.extend(res);
                handle_results::display_as_table(quervec.clone());
                let _ = handle_results::write_to_csv(quervec, &handle_results::get_file_name());
            }
            Err(err) => println!("Connection error (Clickhouse) : {err:?}"),
        },

        handle_databases::Engine::Both => {
            match handle_queries::exec_pg(run_num) {
                Ok(res) => {
                    quervec.extend(res);
                }
                Err(err) => println!("Connection error (PostgreSQL): {err:?}"),
            }
            match handle_queries::exec_ch(run_num) {
                Ok(res) => {
                    quervec.extend(res);
                }
                Err(err) => println!("Connection error (Clickhouse) : {err:?}"),
            }
            if quervec.len() == 6 && !handle_args::ratio_disabled() {
                handle_times::create_ratios(&mut quervec)
            }
            handle_results::display_as_table(quervec.clone());
            let _ = handle_results::write_to_csv(quervec, &handle_results::get_file_name());
        }
    }
}
