use crate::handle_databases;
use tabled::{Table, Tabled};
use std::{time::{Duration}};




#[derive(Tabled)]
pub struct QueryResults{
    pub engine: handle_databases::Engine,
    pub count_per_level:String,
    pub errors_per_hour:String,
    pub p95_per_endpoint:String,
    pub point_lookup:String,
}



pub fn display_as_table(times: Vec<QueryResults>){ // ideally modify this to display a proper table instead of an hardcoded one
    let table_toprint = Table::new(times);
    println!("{}", table_toprint);
}



pub fn handle_times(mut times_vec: Vec<Duration>) -> Vec<Duration> {
    times_vec.remove(0);
    times_vec.sort();
    println!("Query times: {:?}", times_vec);
    times_vec
}

pub fn find_median(times_vec: Vec<Duration>) -> Duration {
    let len = times_vec.len();
    if len % 2 == 0 {
        let med = times_vec[len / 2 + 1];
        return med;
    } else {
        let med = times_vec[len / 2];
        return med;
    }
}


