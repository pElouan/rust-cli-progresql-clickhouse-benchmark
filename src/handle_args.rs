use std::sync::LazyLock;

use clap::Parser;

use crate::handle_databases::{
    self,
};

#[derive(Parser)]
#[command(name = "Database Benchmark CLI")]
pub struct Args {
    #[arg(
        long,
        help = "Number of times each query should be ran",
        default_value_t = 5
    )]
    pub runs: u32,

    #[arg(
        long,
        help = "Number of times each query should be ran",
        default_value_t = 1
    )]
    pub warmup: u32,

    #[arg(long, help = "Which databases should be used", default_value = "both")]
    pub engine: handle_databases::Engine,

    #[arg(
        long,
        help = "Disables the display of a ratio between the two databases",
        default_value_t = false
    )]
    pub noratio: bool,

    #[arg(
        long,
        help = "Disables the Shortest and Longest rows",
        default_value_t = false
    )]
    pub medonly: bool,
}

static ARGUMENTS: LazyLock<Args> = LazyLock::new(Args::parse);

pub fn get_run_num() -> u32 { ARGUMENTS.runs }

pub fn get_engine() -> handle_databases::Engine { ARGUMENTS.engine }

pub fn ratio_disabled() -> bool { ARGUMENTS.noratio }

pub fn sl_disabled() -> bool { ARGUMENTS.medonly }

pub fn get_warmup_num() -> u32 { ARGUMENTS.warmup }
