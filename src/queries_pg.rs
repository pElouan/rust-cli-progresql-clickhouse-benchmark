use std::time::{
    Duration,
    Instant,
};


use crate::handle_queries::QueryResults;
use crate::handle_results::{TableRow, create_tablerow};
use crate::handle_times::find_times;
use crate::handle_args;

// could be moved to another file for clarity purposes
pub fn execute_pg_queries(
    pglclient: &mut postgres::Client,
    nb: u32,
) -> Vec<TableRow> {
    let cpl_result: QueryResults = cpl_query_pg(pglclient, nb);
    let eph_result = eph_query_pg(pglclient, nb);
    let npe_result = npe_query_pg(pglclient, nb);
    let point_result = point_query_pg(pglclient, nb);
    

    let quer_resul_med = create_tablerow(
        String::from("PostgreSQL Med"), 
        cpl_result.median, 
        eph_result.median,
        npe_result.median,
        point_result.median,
    );

    
    if !handle_args::sl_disabled() {
        let quer_resul_short = create_tablerow(
            String::from("Postgres Short"),
            cpl_result.shortest.unwrap_or(Duration::from_secs(0)),
            eph_result.shortest.unwrap_or(Duration::from_secs(0)),
            npe_result.shortest.unwrap_or(Duration::from_secs(0)),
            point_result.shortest.unwrap_or(Duration::from_secs(0)),
        );

        let quer_resul_long = create_tablerow(
            String::from("Postgres Long"),
            cpl_result.longest.unwrap_or(Duration::from_secs(0)),
            eph_result.longest.unwrap_or(Duration::from_secs(0)),
            npe_result.longest.unwrap_or(Duration::from_secs(0)),
            point_result.longest.unwrap_or(Duration::from_secs(0)),
        );
        vec![quer_resul_short, quer_resul_med, quer_resul_long]
    } else {
        vec![quer_resul_med]
    }
}

// all of this can be improved with a generic "query_pg" function
fn point_query_pg(
    pgl_client: &mut postgres::Client,
    nb: u32,
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
) -> QueryResults {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
