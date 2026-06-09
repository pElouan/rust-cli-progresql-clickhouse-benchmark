use std::{time::{Duration, Instant}};
use crate::{handle_databases, conversion_handlers, handle_times::*};

pub fn execute_ch_queries(chAgent: &mut ureq::Agent, nb:u32, engine:handle_databases::Engine) {
    let ninefive_per_handpoint = conversion_handlers::dur_to_str(point_query_pg(chAgent, nb));
    println!("{}", ninefive_per_handpoint);






}


// all of this can be improved with a generic "query_pg" function 
fn point_query_pg(ch_client:&mut ureq::Agent, nb: u32) -> Duration{
    let mut times: Vec<Duration> = Vec::new(); 
        for _i in 0..nb+1 {
            let timer: Instant= Instant::now();
            match ch_client.post("http://localhost:8123/").send("SELECT id, level, service, endpoint FROM logs WHERE id = 5000000;") {
                Ok(_rows) => {times.push(timer.elapsed());},
                Err(err) => {eprintln!("Query error: {:?}", err); break;},
            }   
        } 
        times = handle_times(times);
        return find_median(times);
}




