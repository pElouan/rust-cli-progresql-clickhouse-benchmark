use std::sync::LazyLock;

use clap::{
    Parser,
};

use crate::handle_databases::{self};

#[derive(Parser)]
#[command(name = "Database Benchmark CLI")]
pub struct Args {
    #[arg(
        long,
        help = "Number of times each query should be ran",
        default_value_t = 5
    )]
    pub runs: u32,

    #[arg(long, help = "Which databases should be used", default_value = "both")]
    pub engine: handle_databases::Engine,
}



static ARGUMENTS: LazyLock<Args> = LazyLock::new(Args::parse);

pub fn get_run_num() -> u32 { ARGUMENTS.runs }

pub fn get_engine() -> handle_databases::Engine { ARGUMENTS.engine}
