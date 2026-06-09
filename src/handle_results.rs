use tabled::{Table, Tabled};

use crate::handle_times::round_f64_3dec;

#[derive(Tabled)]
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
            count_per_level: round_f64_3dec(&times[0].count_per_level / &times[1].count_per_level),
            errors_per_hour: round_f64_3dec(&times[0].errors_per_hour / &times[1].errors_per_hour),
            p95_per_endpoint: round_f64_3dec(
                &times[0].p95_per_endpoint / &times[1].errors_per_hour,
            ),
            point_lookup: round_f64_3dec(&times[0].point_lookup / &times[1].point_lookup),
        };
        times.push(ratio);
    }

    let table_toprint = Table::new(times);
    println!("{}", table_toprint);
}
