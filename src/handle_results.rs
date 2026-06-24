use std::fs;
use std::path::Path;
use std::time::Duration;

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
