pub fn parse_u32(input: &str) -> Result<u32, std::num::ParseIntError> {
   let number = input.parse::<u32>()?;
    Ok(number)

}
 // should eventually turn this into a general handler, cba to do it rn