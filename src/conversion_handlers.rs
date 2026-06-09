use std::{time::{Duration}};

pub fn parse_u32(input: &str) -> Result<u32, std::num::ParseIntError> {
   let number = input.parse::<u32>()?;
    Ok(number)

}
 // should eventually turn this into a general handler, cba to do it rn

pub fn dur_to_str(input: Duration) -> String {
    let dur2 = Duration::from_millis(0_01);
    let dur_as_int = input.div_duration_f64(dur2);
    format!("{:.5}ms", dur_as_int.to_string())
    // let ms = input.as_millis();
    // let microsec = input.as_micros();
    // format!("{:03}.{:02}", ms, microsec)
}
