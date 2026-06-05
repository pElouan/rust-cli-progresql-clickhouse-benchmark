use std::{time::{Duration, Instant}};
use crate::{display_time, handle_databases, conversion_handlers};




// could be moved to another file for clarity purposes
pub fn execute_queries(pglclient: &mut postgres::Client, nb: u32, engine:handle_databases::Engine) -> display_time::Query_results { 
    let count_per_level = conversion_handlers::dur_to_str(cpl_query_pg(pglclient, nb));
    let errors_per_hour = conversion_handlers::dur_to_str(eph_query_pg(pglclient, nb));
    let latency_per_endpoint = conversion_handlers::dur_to_str(lpe_query_pg(pglclient, nb));
    let ninefive_per_handpoint:String  = conversion_handlers::dur_to_str(point_query_pg(pglclient, nb));
    let quer_resul: display_time::Query_results = display_time::Query_results{
        engine: engine, 
        count_per_level: count_per_level,
        errors_per_hour: errors_per_hour,
        p95_per_endpoint: latency_per_endpoint,
        point_lookup: ninefive_per_handpoint,
    };
    quer_resul

}





// all of this can be improved with a generic "query_pg" function that takes a vector of strings (requests)
fn point_query_pg(pgl_client:&mut postgres::Client, nb: u32) -> Duration{
    let mut times: Vec<Duration> = Vec::new(); 
        for _i in 0..nb+1 {
            let timer: Instant= Instant::now();
            match pgl_client.query("SELECT id, level, service, endpoint FROM logs WHERE id = 5000000;", &[]) {
                Ok(_rows) => {times.push(timer.elapsed());},
                Err(err) => {eprintln!("Query error: {:?}", err); break;},
            }   

        } 
        times = handle_times(times);
        return find_median(times);
}


fn lpe_query_pg(pgl_client:&mut postgres::Client, nb: u32) -> Duration{
    let mut times: Vec<Duration> = Vec::new(); 
        for _i in 0..nb+1 {
            let timer: Instant= Instant::now();
            match pgl_client.query("SELECT endpoint,        round(avg(duration_ms)) AS avg_ms,        percentile_cont(0.95) WITHIN GROUP (ORDER BY duration_ms) AS p95_ms FROM logs GROUP BY endpoint ORDER BY p95_ms DESC;", &[]) {
                Ok(_rows) => {times.push(timer.elapsed());},
                Err(err) => {eprintln!("Query error: {:?}", err); break;},
            }   

        } 
        times = handle_times(times);
        return find_median(times);
}

fn eph_query_pg(pgl_client:&mut postgres::Client, nb: u32) -> Duration{
    let mut times: Vec<Duration> = Vec::new(); 
        for _i in 0..nb+1 {
            let timer: Instant= Instant::now();
            match pgl_client.query("SELECT date_trunc('hour', ts) AS hour, count(*) AS errors FROM logs WHERE level = 'ERROR' GROUP BY hour ORDER BY hour;", &[]) {
                Ok(_rows) => {times.push(timer.elapsed());},
                Err(err) => {eprintln!("Query error: {:?}", err); break;},
            }   

        } 
        times = handle_times(times);
        return find_median(times);
}

fn cpl_query_pg(pgl_client:&mut postgres::Client, nb: u32) -> Duration{
    let mut times: Vec<Duration> = Vec::new(); 
        for _i in 0..nb+1 {
            let timer: Instant= Instant::now();
            match pgl_client.query("SELECT level, count(*) AS n FROM logs GROUP BY level ORDER BY n DESC;", &[]) {
                Ok(_rows) => {times.push(timer.elapsed());},
                Err(err) => {eprintln!("Query error: {:?}", err); break;},
            }   

        } 
        times = handle_times(times);
        return find_median(times);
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






