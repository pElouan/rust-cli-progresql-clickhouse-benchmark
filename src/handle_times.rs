use std::time::Duration;

use crate::conversion_handlers::round_f64_3dec;
use crate::handle_args;
use crate::handle_queries::QueryResults;
use crate::handle_results::TableRow;

fn sort_times(mut times_vec: Vec<Duration>) -> Vec<Duration> {
    if !times_vec.is_empty() {
        handle_warmup(&mut times_vec);
        times_vec.sort();
    }
    times_vec
}

fn handle_warmup(times_vec: &mut Vec<Duration>) {
    let warmup = handle_args::get_warmup_num() as usize;
    times_vec.drain(0..warmup);
}

fn find_median(times_vec: &[Duration]) -> Duration {
    if !times_vec.is_empty() {
        let len = times_vec.len();
        let mid = len / 2;
        if len.is_multiple_of(2) {
            (times_vec[mid - 1] + times_vec[mid]) / 2
        } else {
            times_vec[mid]
        }
    } else {
        Duration::from_secs(0)
    }
}

fn find_longest(times_vec: &[Duration]) -> Duration {
    if !times_vec.is_empty() {
        let len = times_vec.len();
        times_vec[len - 1]
    } else {
        Duration::from_secs(0)
    }
}

fn find_shortest(times_vec: &[Duration]) -> Duration {
    if !times_vec.is_empty() {
        times_vec[0]
    } else {
        Duration::from_secs(0)
    }
}

pub fn find_times(mut times_vec: Vec<Duration>) -> QueryResults {
    times_vec = sort_times(times_vec);

    let mut quer_res = QueryResults {
        shortest: None,
        median: find_median(&times_vec),
        longest: None,
    };

    if !handle_args::sl_disabled() {
        quer_res.shortest = Some(find_shortest(&times_vec));
        quer_res.longest = Some(find_longest(&times_vec));
    }
    quer_res
}

pub fn create_ratios(times: &mut Vec<TableRow>) {
    // could eventually handle short/long/med with a struct and refer to it that way

    if !handle_args::sl_disabled() && times.len() > 4 {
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

#[cfg(test)]
mod test {
    use std::time::Duration;

    use super::find_median;

    #[test]
    fn test_find_median_even_four_elements() {
        let times_vec = vec![
            Duration::from_millis(100),
            Duration::from_millis(200),
            Duration::from_millis(300),
            Duration::from_millis(400),
        ];
        let median = find_median(&times_vec);
        assert_eq!(median, Duration::from_millis(250));
    }

    #[test]
    fn test_find_median_even_two_elements() {
        let times_vec = vec![Duration::from_millis(100), Duration::from_millis(200)];
        let median = find_median(&times_vec);
        assert_eq!(median, Duration::from_millis(150));
    }

    #[test]
    fn test_find_median_even_six_elements() {
        let times_vec = vec![
            Duration::from_millis(100),
            Duration::from_millis(200),
            Duration::from_millis(300),
            Duration::from_millis(400),
            Duration::from_millis(500),
            Duration::from_millis(600),
        ];
        let median = find_median(&times_vec);
        assert_eq!(median, Duration::from_millis(350));
    }

    #[test]
    fn test_find_median_odd_three_elements() {
        let times_vec = vec![
            Duration::from_millis(100),
            Duration::from_millis(200),
            Duration::from_millis(300),
        ];
        let median = find_median(&times_vec);
        assert_eq!(median, Duration::from_millis(200));
    }

    #[test]
    fn test_find_median_odd_five_elements() {
        let times_vec = vec![
            Duration::from_millis(100),
            Duration::from_millis(200),
            Duration::from_millis(300),
            Duration::from_millis(400),
            Duration::from_millis(500),
        ];
        let median = find_median(&times_vec);
        assert_eq!(median, Duration::from_millis(300));
    }

    #[test]
    fn test_find_median_odd_single_element() {
        let times_vec = vec![Duration::from_millis(100)];
        let median = find_median(&times_vec);
        assert_eq!(median, Duration::from_millis(100));
    }

    #[test]
    fn test_find_median_empty_vector() {
        let times_vec: Vec<Duration> = vec![];
        let median = find_median(&times_vec);
        assert_eq!(median, Duration::from_secs(0));
    }
}
