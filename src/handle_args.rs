use std::env::{self, Args};
use crate::parse_u32_handler;
use crate::queries;


pub fn get_arguments() -> Vec<String> {
    let mut arguments: Vec<String> = env::args().collect();
    arguments
}


pub fn get_run_num(vec_args: Vec<String>) -> u32 {
    let mut is_present = false;
    let mut run_num: Result<u32, std::num::ParseIntError> = Ok(5);
    for i in &vec_args {
       if is_present{
            run_num = parse_u32_handler::parse_u32(i);
            break;
       }
        if i == "--runs" {
            is_present = true; // sets the flag to true, which will trigger the if statement in the next iteration 
        }
    }
    match run_num  {
        Ok(num) => num, // if parsing was successfull, return the value
        Err(e) => {
            println!("Error parsing run number: {:?}, assuming default value (5)", e); // if parsing failed, returns 5 & show the error
             5
        }
    }
}

pub fn get_engine(vec_args: Vec<String>) -> queries::Engine {
    let mut is_present = false;
    let mut engine: queries::Engine = queries::Engine::Both; 
    for i in &vec_args {
       if is_present{
            match i.as_str() {
                "pg" => engine = queries::Engine::Postgres,
                "ch" => engine = queries::Engine::Clickhouse,
                "both" => engine = queries::Engine::Both,
                _ => println!("Invalid engine specified: {:?}, assuming default value (both). \n Reminder : the valid options are : pg , cg , both", i),
            } 
            break;
       }
        if i == "--engine" {
            is_present = true; 
        }
    }
    



    engine
}



