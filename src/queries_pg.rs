use std::time::{
    Duration,
    Instant,
};

use crate::conversion_handlers;
use crate::handle_results::QueryResults;
use crate::handle_times::find_times;

// could be moved to another file for clarity purposes
pub fn execute_pg_queries(
    pglclient: &mut postgres::Client,
    nb: u32,
) -> Vec<QueryResults> {
    let point_vec = point_query_pg(pglclient, nb);
    let npe_vec = npe_query_pg(pglclient, nb);
    let eph_vec = eph_query_pg(pglclient, nb);
    let cpl_vec = cpl_query_pg(pglclient, nb);

    let quer_resul_med: QueryResults = QueryResults {
        label: String::from("PostgreSQL Med"),
        point_lookup: conversion_handlers::dur_to_f64(point_vec[1]),
        p95_per_endpoint: conversion_handlers::dur_to_f64(npe_vec[1]),
        count_per_level: conversion_handlers::dur_to_f64(cpl_vec[1]),
        errors_per_hour: conversion_handlers::dur_to_f64(eph_vec[1]),
    };
    let quer_resul_short: QueryResults = QueryResults {
        label: String::from("PostgreSQL Short"),
        point_lookup: conversion_handlers::dur_to_f64(point_vec[0]),
        p95_per_endpoint: conversion_handlers::dur_to_f64(npe_vec[0]),
        count_per_level: conversion_handlers::dur_to_f64(cpl_vec[0]),
        errors_per_hour: conversion_handlers::dur_to_f64(eph_vec[0]),
    };
    let quer_resul_long: QueryResults = QueryResults {
        label: String::from("PostgreSQL Long"),
        point_lookup: conversion_handlers::dur_to_f64(point_vec[2]),
        p95_per_endpoint: conversion_handlers::dur_to_f64(npe_vec[2]),
        count_per_level: conversion_handlers::dur_to_f64(cpl_vec[2]),
        errors_per_hour: conversion_handlers::dur_to_f64(eph_vec[2]),
    };
    vec![quer_resul_short, quer_resul_med, quer_resul_long]
}

// all of this can be improved with a generic "query_pg" function
fn point_query_pg(
    pgl_client: &mut postgres::Client,
    nb: u32,
) -> Vec<Duration> {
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
) -> Vec<Duration> {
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
) -> Vec<Duration> {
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
) -> Vec<Duration> {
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
