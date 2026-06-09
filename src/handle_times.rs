use std::time::Duration;

pub fn handle_times(mut times_vec: Vec<Duration>) -> Vec<Duration> {
    if times_vec.len() != 0 {
        times_vec.remove(0);
        times_vec.sort();
        println!("Query times: {:?}", times_vec);
    }
    times_vec
}

pub fn find_median(times_vec: Vec<Duration>) -> Duration {
    if times_vec.len() != 0 {
        let len = times_vec.len();
        if len % 2 == 0 {
            let med = times_vec[len / 2 + 1];
            return med;
        } else {
            let med = times_vec[len / 2];
            return med;
        }
    } else {
        return Duration::from_secs(0);
    }
}

pub fn round_f64_3dec(mut time: f64) -> f64 {
    time = time * 1000.0;
    return (time.round()) / 1000.0;
}
