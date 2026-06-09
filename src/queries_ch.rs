use std::time::{Duration, Instant};

use crate::conversion_handlers;
use crate::handle_results::QueryResults;
use crate::handle_times::*;

pub fn execute_ch_queries(ch_agent: &mut ureq::Agent, nb: u32) -> QueryResults {
    let count_per_level =
        round_f64_3dec(conversion_handlers::dur_to_f64(cpl_query_ch(ch_agent, nb)));
    let errors_per_hour =
        round_f64_3dec(conversion_handlers::dur_to_f64(eph_query_ch(ch_agent, nb)));
    let latency_per_endpoint =
        round_f64_3dec(conversion_handlers::dur_to_f64(lpe_query_ch(ch_agent, nb)));
    let ninefive_per_handpoint: f64 = round_f64_3dec(conversion_handlers::dur_to_f64(
        point_query_ch(ch_agent, nb),
    ));
    let quer_resul: QueryResults = QueryResults {
        engine: String::from("Clickhouse"),
        count_per_level: count_per_level,
        errors_per_hour: errors_per_hour,
        p95_per_endpoint: latency_per_endpoint,
        point_lookup: ninefive_per_handpoint,
    };
    quer_resul
}

// all of this can be improved with a generic "query_pg" function
fn point_query_ch(ch_client: &mut ureq::Agent, nb: u32) -> Duration {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
        let timer: Instant = Instant::now();
        match ch_client
            .post("http://localhost:8123/")
            .send("SELECT id, level, service, endpoint FROM logs WHERE id = 5000000;")
        {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {:?}", err);
                break;
            }
        }
    }
    times = handle_times(times);
    return find_median(times);
}

fn lpe_query_ch(ch_client: &mut ureq::Agent, nb: u32) -> Duration {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
        let timer: Instant = Instant::now();
        match ch_client.post("http://localhost:8123/").send(
            "SELECT endpoint,        round(avg(duration_ms)) AS avg_ms,        \
             quantile(0.95)(duration_ms) AS p95_ms FROM logs GROUP BY endpoint ORDER BY p95_ms \
             DESC;",
        ) {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {:?}", err);
                break;
            }
        }
    }
    times = handle_times(times);
    return find_median(times);
}

fn eph_query_ch(ch_client: &mut ureq::Agent, nb: u32) -> Duration {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
        let timer: Instant = Instant::now();
        match ch_client.post("http://localhost:8123/").send(
            "SELECT toStartOfHour(ts) AS hour, count(*) AS errors FROM logs WHERE level = 'ERROR' \
             GROUP BY hour ORDER BY hour;",
        ) {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {:?}", err);
                break;
            }
        }
    }
    times = handle_times(times);
    return find_median(times);
}

fn cpl_query_ch(ch_client: &mut ureq::Agent, nb: u32) -> Duration {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
        let timer: Instant = Instant::now();
        match ch_client
            .post("http://localhost:8123/")
            .send("SELECT level, count(*) AS n FROM logs GROUP BY level ORDER BY n DESC;")
        {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {:?}", err);
                break;
            }
        }
    }
    times = handle_times(times);
    return find_median(times);
}
