use std::env::{
    self,
};

use crate::{
    conversion_handlers,
    handle_databases,
};

pub fn get_arguments() -> Vec<String> {
    let arguments: Vec<String> = env::args().collect();
    arguments
}

pub fn get_run_num(vec_args: Vec<String>) -> u32 {
    let mut is_present = false;
    let mut run_num: Result<u32, std::num::ParseIntError> = Ok(5);
    for i in &vec_args {
        if is_present {
            run_num = conversion_handlers::parse_u32(i);
            break;
        }
        if i == "--runs" {
            is_present = true; // sets the flag to true, which will trigger the if statement in the next iteration 
        }
    }
    match run_num {
        Ok(num) => num, // if parsing was successfull, return the value
        Err(e) => {
            println!(
                "Error parsing run number: {:?}, assuming default value (5)",
                e
            ); // if parsing failed, returns 5 & show the error
            5
        }
    }
}

pub fn get_engine(vec_args: Vec<String>) -> handle_databases::Engine {
    let mut is_present = false;
    let mut engine: handle_databases::Engine = handle_databases::Engine::Both;
    for i in &vec_args {
        if is_present {
            match i.as_str() {
                "pg" => engine = handle_databases::Engine::Postgres,
                "ch" => engine = handle_databases::Engine::Clickhouse,
                "both" => engine = handle_databases::Engine::Both,
                _ => println!(
                    "Invalid engine specified: {:?}, assuming default value (both). \n Reminder : \
                     the valid options are : pg , cg , both",
                    i
                ),
            }
            break;
        }
        if i == "--engine" {
            is_present = true;
        }
    }

    engine
}
