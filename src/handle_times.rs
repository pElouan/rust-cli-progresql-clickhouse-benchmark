use std::time::Duration;

pub fn handle_times(mut times_vec: Vec<Duration>) -> Vec<Duration> {
    if !times_vec.is_empty() {
        times_vec.remove(0);
        times_vec.sort();
        println!("Query times: {:?}", times_vec);
    }
    times_vec
}

pub fn find_median(times_vec: Vec<Duration>) -> Duration {
    if !times_vec.is_empty() {
        let len = times_vec.len();
        if len.is_multiple_of(2) && len != 2 {
            let med = times_vec[len / 2 + 1];
            med
        } else {
            let med = times_vec[len / 2];
            med
        }
    } else {
        Duration::from_secs(0)
    }
}

pub fn round_f64_3dec(mut time: f64) -> f64 {
    time *= 1000.0;
    (time.round()) / 1000.0
}
