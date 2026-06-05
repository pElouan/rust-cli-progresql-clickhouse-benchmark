use std::{time::{Duration}};
use crate::handle_databases;
use tabled::{Table, Tabled};




#[derive(Tabled)]
pub struct Query_results{
    pub engine: handle_databases::Engine,
    pub count_per_level:String,
    pub errors_per_hour:String,
    pub p95_per_endpoint:String,
    pub point_lookup:String,
}



pub fn display_as_table(times: Vec<Query_results>){ // ideally modify this to display a proper table instead of an hardcoded one
    let table_toprint = Table::new(times);
    println!("{}", table_toprint);
}


