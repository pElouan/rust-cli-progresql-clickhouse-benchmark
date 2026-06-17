use std::fs;
use std::path::Path;

use chrono::prelude::*;
use serde::Serialize;
use tabled::Tabled;

use crate::handle_times::round_f64_3dec;
#[derive(Tabled, Serialize, Clone)]
pub struct QueryResults {
    pub engine: String,
    pub count_per_level: f64,
    pub errors_per_hour: f64,
    pub p95_per_endpoint: f64,
    pub point_lookup: f64,
}

pub fn display_as_table(mut times: Vec<QueryResults>) {
    if times.len() == 2 {
        let ratio: QueryResults = QueryResults {
            engine: String::from("Ratio (PGSQL / CH)"),
            count_per_level: round_f64_3dec(times[0].count_per_level / times[1].count_per_level),
            errors_per_hour: round_f64_3dec(times[0].errors_per_hour / times[1].errors_per_hour),
            p95_per_endpoint: round_f64_3dec(times[0].p95_per_endpoint / times[1].p95_per_endpoint),
            point_lookup: round_f64_3dec(times[0].point_lookup / times[1].point_lookup),
        };
        times.push(ratio);
    }

    let table_toprint = tabled::Table::new(times);
    println!("{}", table_toprint);
}

pub fn write_to_csv(
    times: Vec<QueryResults>,
    filename: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut wtr = csv::Writer::from_path(filename)?;

    for result in times {
        wtr.serialize(result)?;
    }

    wtr.flush()?;
    println!("Results written to {}", filename);
    Ok(())
}

pub fn get_file_name() -> String {
    let output_dir = Path::new("output");

    if !output_dir.exists() {
        match fs::create_dir_all(output_dir) {
            Ok(_) => (),
            Err(e) => println!("Error creating the output directory : {:?}", e),
        }
    }

    let date_as_string = Utc::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    format!("output/{}.csv", date_as_string)
}
