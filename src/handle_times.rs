use std::time::Duration;

pub fn handle_times(mut times_vec: Vec<Duration>) -> Vec<Duration> {
    if !times_vec.is_empty() {
        times_vec.remove(0);
        times_vec.sort();
    }
    times_vec
}

pub fn find_median(times_vec: Vec<Duration>) -> Duration {
    if !times_vec.is_empty() {
        let len = times_vec.len();
        if len.is_multiple_of(2) && len != 2 {
            times_vec[len / 2 + 1]
        } else {
            times_vec[len / 2]
        }
    } else {
        Duration::from_secs(0)
    }
}

pub fn round_f64_3dec(mut time: f64) -> f64 {
    time *= 1000.0;
    (time.round()) / 1000.0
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
        let median = find_median(times_vec);
        assert_eq!(median, Duration::from_millis(300));
    }

    #[test]
    fn test_find_median_even_two_elements() {
        let times_vec = vec![Duration::from_millis(100), Duration::from_millis(200)];
        let median = find_median(times_vec);
        assert_eq!(median, Duration::from_millis(200));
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
        let median = find_median(times_vec);
        assert_eq!(median, Duration::from_millis(400));
    }

    #[test]
    fn test_find_median_odd_three_elements() {
        let times_vec = vec![
            Duration::from_millis(100),
            Duration::from_millis(200),
            Duration::from_millis(300),
        ];
        let median = find_median(times_vec);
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
        let median = find_median(times_vec);
        assert_eq!(median, Duration::from_millis(300));
    }

    #[test]
    fn test_find_median_odd_single_element() {
        let times_vec = vec![Duration::from_millis(100)];
        let median = find_median(times_vec);
        assert_eq!(median, Duration::from_millis(100));
    }

    #[test]
    fn test_find_median_empty_vector() {
        let times_vec: Vec<Duration> = vec![];
        let median = find_median(times_vec);
        assert_eq!(median, Duration::from_secs(0));
    }
}
