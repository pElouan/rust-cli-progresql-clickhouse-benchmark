use std::{time::{Duration}};

pub fn parse_u32(input: &str) -> Result<u32, std::num::ParseIntError> {
   let number = input.parse::<u32>()?;
    Ok(number)

}
 // should eventually turn this into a general handler, cba to do it rn

pub fn dur_to_str(input: Duration) -> String {
    let ms = input.as_millis();
    let microsec = input.subsec_micros();
    format!("{:03}.{:02}", ms, microsec)
}
