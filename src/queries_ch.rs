use std::time::{
    Duration,
    Instant,
};

use crate::handle_args;
use crate::handle_queries::QueryResults;
use crate::handle_results::DatabaseResults;
use crate::handle_times::find_times;

pub fn execute_ch_queries(
    ch_agent: &ureq::Agent,
    nb: u32,
    url: String,
) -> DatabaseResults {
    let warmup_num = handle_args::get_warmup_num();
    DatabaseResults {
        label: String::from("Clickhouse"),
        count_per_level: cpl_query_ch(ch_agent, nb, &url, warmup_num),
        errors_per_hour: eph_query_ch(ch_agent, nb, &url, warmup_num),
        p95_per_endpoint: npe_query_ch(ch_agent, nb, &url, warmup_num),
        point_lookup: point_query_ch(ch_agent, nb, &url, warmup_num),
    }
}

fn point_query_ch(
    ch_client: &ureq::Agent,
    nb: u32,
    url: &String,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match ch_client
            .post(url)
            .send("SELECT id, level, service, endpoint FROM logs WHERE id = 5000000;")
        {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {err:?}");
                break;
            }
        }
    }
    find_times(times)
}

fn npe_query_ch(
    // P95 per endpoint
    ch_client: &ureq::Agent,
    nb: u32,
    url: &String,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match ch_client.post(url).send(
            "SELECT endpoint, round(avg(duration_ms)) AS avg_ms, quantileExact(0.95)(duration_ms) \
             AS p95_ms FROM logs GROUP BY endpoint ORDER BY p95_ms DESC;",
        ) {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {err:?}");
                break;
            }
        }
    }
    find_times(times)
}

fn eph_query_ch(
    ch_client: &ureq::Agent,
    nb: u32,
    url: &String,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match ch_client.post(url).send(
            "SELECT toStartOfHour(ts) AS hour, count(*) AS errors FROM logs WHERE level = 'ERROR' \
             GROUP BY hour ORDER BY hour;",
        ) {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {err:?}");
                break;
            }
        }
    }
    find_times(times)
}

fn cpl_query_ch(
    ch_client: &ureq::Agent,
    nb: u32,
    url: &String,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match ch_client
            .post(url)
            .send("SELECT level, count(*) AS n FROM logs GROUP BY level ORDER BY n DESC;")
        {
            Ok(_rows) => {
                times.push(timer.elapsed());
            }
            Err(err) => {
                eprintln!("Query error: {err:?}");
                break;
            }
        }
    }
    find_times(times)
}
