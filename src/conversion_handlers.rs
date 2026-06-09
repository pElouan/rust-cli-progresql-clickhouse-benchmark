use std::time::Duration;

pub fn parse_u32(input: &str) -> Result<u32, std::num::ParseIntError> {
    let number = input.parse::<u32>()?;
    Ok(number)
}
// should eventually turn this into a general handler, cba to do it rn

pub fn dur_to_f64(input: Duration) -> f64 {
    return input.as_secs_f64() * 100.0;
}
