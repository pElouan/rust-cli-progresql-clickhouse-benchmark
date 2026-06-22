use std::time::Duration;

pub fn round_f64_3dec(mut time: f64) -> f64 {
    time *= 1000.0;
    (time.round()) / 1000.0
}

pub fn parse_u32(input: &str) -> Result<u32, std::num::ParseIntError> {
    let number = input.parse::<u32>()?;
    Ok(number)
}

pub fn dur_to_f64(input: Duration) -> f64 { round_f64_3dec(input.as_secs_f64() * 1000.0) }
