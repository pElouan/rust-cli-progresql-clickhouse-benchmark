use crate::handle_results::QueryResults;
pub mod conversion_handlers;
mod handle_args;
mod handle_databases;
pub mod handle_queries;
pub mod handle_results;
pub mod handle_times;
pub mod queries_ch;
pub mod queries_pg;
pub mod handle_config;


fn main() {
    if !handle_config::check_config(){println!("\nCreated the default config files. Please set-them up then run again."); return;}


    let args = handle_args::get_arguments();
    let run_num: u32 = handle_args::get_run_num(args.clone());
    let engine = handle_args::get_engine(args.clone());
    let mut quervec: Vec<QueryResults> = Vec::new(); // obligatory to ensure display_as_table handles single engine & Both engines at once
    handle_config::check_config();
    match engine {
        handle_databases::Engine::Postgres => {
            match handle_queries::exec_pg(run_num) {
                // theoretically, this is useless, but just to be sure
                Ok(res) => {
                    quervec.push(res);
                    handle_results::display_as_table(quervec.clone());
                    let _ = handle_results::write_to_csv(quervec, &handle_results::get_file_name());
                }
                Err(_err) => (),
            }
        }

        handle_databases::Engine::Clickhouse => match handle_queries::exec_ch(run_num) {
            Ok(res) => {
                quervec.push(res);
                handle_results::display_as_table(quervec.clone());
                let _ = handle_results::write_to_csv(quervec, &handle_results::get_file_name());
            }
            Err(_err) => (),
        },

        handle_databases::Engine::Both => {
            match handle_queries::exec_pg(run_num) {
                // theoretically, this is useless, but just to be sure
                Ok(res) => {
                    quervec.push(res);
                }
                Err(_err) => (),
            }
            match handle_queries::exec_ch(run_num) {
                // theoretically, this is useless, but just to be sure
                Ok(res) => {
                    quervec.push(res);
                }
                Err(_err) => (),
            }

            handle_results::display_as_table(quervec.clone());
            let _ = handle_results::write_to_csv(quervec, &handle_results::get_file_name());
        }
    }
}
