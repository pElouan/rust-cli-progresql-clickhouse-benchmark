use std::time::{
    Duration,
    Instant,
};

use crate::handle_args;
use crate::handle_queries::QueryResults;
use crate::handle_results::{
    TableRow,
    create_tablerow,
};
use crate::handle_times::find_times;

pub fn execute_ch_queries(
    ch_agent: &ureq::Agent,
    nb: u32,
    url: String,
) -> Vec<TableRow> {
    let point_result = point_query_ch(ch_agent, nb, &url);
    let npe_result = npe_query_ch(ch_agent, nb, &url);
    let eph_result = eph_query_ch(ch_agent, nb, &url);
    let cpl_result = cpl_query_ch(ch_agent, nb, &url);

    let quer_resul_med = create_tablerow(
        String::from("Clickhouse Med"),
        cpl_result.median,
        eph_result.median,
        npe_result.median,
        point_result.median,
    );

    if !handle_args::sl_disabled() {
        let quer_resul_short = create_tablerow(
            String::from("Clickhouse Short"),
            cpl_result.shortest.unwrap_or(Duration::from_secs(0)),
            eph_result.shortest.unwrap_or(Duration::from_secs(0)),
            npe_result.shortest.unwrap_or(Duration::from_secs(0)),
            point_result.shortest.unwrap_or(Duration::from_secs(0)),
        );

        let quer_resul_long = create_tablerow(
            String::from("Clickhouse Long"),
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

fn point_query_ch(
    ch_client: &ureq::Agent,
    nb: u32,
    url: &String,
) -> QueryResults {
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
) -> QueryResults {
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
) -> QueryResults {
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
) -> QueryResults {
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
