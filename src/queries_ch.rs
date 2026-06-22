use std::time::{
    Duration,
    Instant,
};

use crate::conversion_handlers;
use crate::handle_results::QueryResults;
use crate::handle_times::find_times;

pub fn execute_ch_queries(
    ch_agent: &ureq::Agent,
    nb: u32,
    url: String,
) -> Vec<QueryResults> {
    let point_vec = point_query_ch(ch_agent, nb, &url);
    let npe_vec = npe_query_ch(ch_agent, nb, &url);
    let eph_vec = eph_query_ch(ch_agent, nb, &url);
    let cpl_vec = cpl_query_ch(ch_agent, nb, &url);

    let quer_resul_med: QueryResults = QueryResults {
        label: String::from("Clickhouse Med"),
        point_lookup: conversion_handlers::dur_to_f64(point_vec[1]),
        p95_per_endpoint: conversion_handlers::dur_to_f64(npe_vec[1]),
        count_per_level: conversion_handlers::dur_to_f64(cpl_vec[1]),
        errors_per_hour: conversion_handlers::dur_to_f64(eph_vec[1]),
    };
    let quer_resul_short: QueryResults = QueryResults {
        label: String::from("Clickhouse Short"),
        point_lookup: conversion_handlers::dur_to_f64(point_vec[0]),
        p95_per_endpoint: conversion_handlers::dur_to_f64(npe_vec[0]),
        count_per_level: conversion_handlers::dur_to_f64(cpl_vec[0]),
        errors_per_hour: conversion_handlers::dur_to_f64(eph_vec[0]),
    };
    let quer_resul_long: QueryResults = QueryResults {
        label: String::from("Clickhouse Long"),
        point_lookup: conversion_handlers::dur_to_f64(point_vec[2]),
        p95_per_endpoint: conversion_handlers::dur_to_f64(npe_vec[2]),
        count_per_level: conversion_handlers::dur_to_f64(cpl_vec[2]),
        errors_per_hour: conversion_handlers::dur_to_f64(eph_vec[2]),
    };
    vec![quer_resul_short, quer_resul_med, quer_resul_long]
}

fn point_query_ch(
    ch_client: &ureq::Agent,
    nb: u32,
    url: &String,
) -> Vec<Duration> {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
) -> Vec<Duration> {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
) -> Vec<Duration> {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
) -> Vec<Duration> {
    let mut times: Vec<Duration> = Vec::new();
    for _i in 0..nb + 1 {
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
