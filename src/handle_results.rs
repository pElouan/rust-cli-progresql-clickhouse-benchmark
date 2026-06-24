use std::fs;
use std::path::Path;
use std::time::Duration;
use crate::handle_queries::QueryResults;
use crate::handle_args;
use crate::conversion_handlers::{round_f64_3dec, dur_to_f64};
use chrono::prelude::*;
use serde::Serialize;
use tabled::Tabled;
use crate::conversion_handlers;

#[derive(Tabled, Serialize, Clone, Debug)]
pub struct TableRow {
    pub label: String,
    pub count_per_level: f64,
    pub errors_per_hour: f64,
    pub p95_per_endpoint: f64,
    pub point_lookup: f64,
}
pub struct DatabaseResults {
    pub label: String,
    pub count_per_level: QueryResults,
    pub errors_per_hour: QueryResults,
    pub p95_per_endpoint: QueryResults,
    pub point_lookup: QueryResults,
}


pub fn display_as_table(times: Vec<TableRow>) {
    let table_toprint = tabled::Table::new(times);
    println!("{table_toprint}");
}

pub fn write_to_csv(
    times: Vec<TableRow>,
    filename: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut wtr = csv::Writer::from_path(filename)?;

    for result in times {
        wtr.serialize(result)?;
    }

    wtr.flush()?;
    println!("Results written to {filename}");
    Ok(())
}

pub fn get_file_name() -> String {
    let output_dir = Path::new("output");

    if !output_dir.exists() {
        match fs::create_dir_all(output_dir) {
            Ok(_) => (),
            Err(e) => println!("Error creating the output directory : {e:?}"),
        }
    }

    let date_as_string = Utc::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    format!("output/{date_as_string}.csv")
}

pub fn create_tablerow(
    label: String,
    count_per_level: Duration,
    errors_per_hour: Duration,
    p95_per_endpoint: Duration,
    point_lookup: Duration,
) -> TableRow {
    TableRow {
        label,
        count_per_level: conversion_handlers::dur_to_f64(count_per_level),
        errors_per_hour: conversion_handlers::dur_to_f64(errors_per_hour),
        p95_per_endpoint: conversion_handlers::dur_to_f64(p95_per_endpoint),
        point_lookup: conversion_handlers::dur_to_f64(point_lookup),
    }
}

pub fn dbres_to_tablerow(res: DatabaseResults) -> Vec<TableRow> {
    let mut rows: Vec<TableRow> = Vec::new();

    if !handle_args::sl_disabled() {
        rows.push(create_tablerow(
            format!("{} Short", res.label),
            res.count_per_level.shortest.unwrap_or(Duration::from_secs(0)),
            res.errors_per_hour.shortest.unwrap_or(Duration::from_secs(0)),
            res.p95_per_endpoint.shortest.unwrap_or(Duration::from_secs(0)),
            res.point_lookup.shortest.unwrap_or(Duration::from_secs(0)),
        ));
    }

    rows.push(create_tablerow(
        format!("{} Median", res.label),
        res.count_per_level.median,
        res.errors_per_hour.median,
        res.p95_per_endpoint.median,
        res.point_lookup.median,
    ));

    if !handle_args::sl_disabled() {
        rows.push(create_tablerow(
            format!("{} Long", res.label),
            res.count_per_level.longest.unwrap_or(Duration::from_secs(0)),
            res.errors_per_hour.longest.unwrap_or(Duration::from_secs(0)),
            res.p95_per_endpoint.longest.unwrap_or(Duration::from_secs(0)),
            res.point_lookup.longest.unwrap_or(Duration::from_secs(0)),
        ));
    }
    rows
}

pub fn create_ratios(times: &mut Vec<TableRow>) {
    // could eventually handle short/long/med with a struct and refer to it that way

    if !handle_args::sl_disabled() && times.len() > 5 {
        let ratio_med: TableRow = TableRow {
            // todo
            label: String::from("Ratio Med (PGSQL / CH)"),
            count_per_level: round_f64_3dec(times[1].count_per_level / times[4].count_per_level),
            errors_per_hour: round_f64_3dec(times[1].errors_per_hour / times[4].errors_per_hour),
            p95_per_endpoint: round_f64_3dec(times[1].p95_per_endpoint / times[4].p95_per_endpoint),
            point_lookup: round_f64_3dec(times[1].point_lookup / times[4].point_lookup),
        };

        let ratio_short: TableRow = TableRow {
            label: String::from("Ratio Short (PGSQL / CH)"),
            count_per_level: round_f64_3dec(times[0].count_per_level / times[3].count_per_level),
            errors_per_hour: round_f64_3dec(times[0].errors_per_hour / times[3].errors_per_hour),
            p95_per_endpoint: round_f64_3dec(times[0].p95_per_endpoint / times[3].p95_per_endpoint),
            point_lookup: round_f64_3dec(times[0].point_lookup / times[3].point_lookup),
        };

        let ratio_long: TableRow = TableRow {
            label: String::from("Ratio Long (PGSQL / CH)"),
            count_per_level: round_f64_3dec(times[2].count_per_level / times[5].count_per_level),
            errors_per_hour: round_f64_3dec(times[2].errors_per_hour / times[5].errors_per_hour),
            p95_per_endpoint: round_f64_3dec(times[2].p95_per_endpoint / times[5].p95_per_endpoint),
            point_lookup: round_f64_3dec(times[2].point_lookup / times[5].point_lookup),
        };
        times.extend([ratio_short, ratio_med, ratio_long]);
    } else if times.len() > 1 {
        let mut ch_time = 2;
        if handle_args::sl_disabled() {
            ch_time = 1
        }
        let ratio_med: TableRow = TableRow {
            label: String::from("Ratio Med (PGSQL / CH)"),
            count_per_level: round_f64_3dec(
                times[0].count_per_level / times[ch_time].count_per_level,
            ),
            errors_per_hour: round_f64_3dec(
                times[0].errors_per_hour / times[ch_time].errors_per_hour,
            ),
            p95_per_endpoint: round_f64_3dec(
                times[0].p95_per_endpoint / times[ch_time].p95_per_endpoint,
            ),
            point_lookup: round_f64_3dec(times[0].point_lookup / times[ch_time].point_lookup),
        };
        times.extend([ratio_med]);
    }
}
