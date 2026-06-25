use std::time::{
    Duration,
    Instant,
};

use crate::handle_args;
use crate::handle_queries::QueryResults;
use crate::handle_results::DatabaseResults;
use crate::handle_times::find_times;

// could be moved to another file for clarity purposes
pub fn execute_pg_queries(
    pglclient: &mut postgres::Client,
    nb: u32,
) -> DatabaseResults {
    let warmup_num = handle_args::get_warmup_num();
    DatabaseResults {
        label: String::from("Postgres"),
        count_per_level: cpl_query_pg(pglclient, nb, warmup_num),
        errors_per_hour: eph_query_pg(pglclient, nb, warmup_num),
        p95_per_endpoint: npe_query_pg(pglclient, nb, warmup_num),
        point_lookup: point_query_pg(pglclient, nb, warmup_num),
    }
}

// all of this can be improved with a generic "query_pg" function
fn point_query_pg(
    pgl_client: &mut postgres::Client,
    nb: u32,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match pgl_client.query(
            "SELECT id, level, service, endpoint FROM logs WHERE id = 5000000;",
            &[],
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

fn npe_query_pg(
    // p95 latency
    pgl_client: &mut postgres::Client,
    nb: u32,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match pgl_client.query(
            " SELECT endpoint, round(avg(duration_ms)) AS avg_ms, percentile_cont(0.95) WITHIN \
             GROUP (ORDER BY duration_ms) AS p95_ms FROM logs GROUP BY endpoint ORDER BY p95_ms \
             DESC;",
            &[],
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

fn eph_query_pg(
    pgl_client: &mut postgres::Client,
    nb: u32,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match pgl_client.query(
            "SELECT date_trunc('hour', ts) AS hour, count(*) AS errors FROM logs WHERE level = \
             'ERROR' GROUP BY hour ORDER BY hour;",
            &[],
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

fn cpl_query_pg(
    pgl_client: &mut postgres::Client,
    nb: u32,
    warmup: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + warmup {
        let timer: Instant = Instant::now();
        match pgl_client.query(
            "SELECT level, count(*) AS n FROM logs GROUP BY level ORDER BY n DESC;",
            &[],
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
