use std::sync::LazyLock;

use clap::{
    Parser,
    ValueEnum,
};

use crate::handle_databases;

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
    pub engine: EngineArg,
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum EngineArg {
    Pg,
    Ch,
    Both,
}

impl From<EngineArg> for handle_databases::Engine {
    // could most likely be done with a string & without an EngineArg enum)
    fn from(e: EngineArg) -> handle_databases::Engine {
        match e {
            EngineArg::Pg => handle_databases::Engine::Postgres,
            EngineArg::Ch => handle_databases::Engine::Clickhouse,
            EngineArg::Both => handle_databases::Engine::Both,
        }
    }
}

static ARGUMENTS: LazyLock<Args> = LazyLock::new(Args::parse);

pub fn get_run_num() -> u32 { ARGUMENTS.runs }

pub fn get_engine() -> handle_databases::Engine {
    handle_databases::Engine::from(ARGUMENTS.engine)
}
