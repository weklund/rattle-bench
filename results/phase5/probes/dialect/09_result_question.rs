fn parse_pair(text: &str) -> Result<u32, &'static str> {
    let (a, b) = text.split_once(':').ok_or("missing")?;
    let left: u32 = a.parse().map_err(|_| "left")?;
    let right: u32 = b.parse().map_err(|_| "right")?;
    Ok(left + right)
}
fn run() -> Result<u32, &'static str> {
    let value = parse_pair("4:5")?;
    Ok(value)
}
fn main() {
    match run() {
        Ok(v) => println!("{}", v),
        Err(e) => println!("err {}", e),
    }
}
