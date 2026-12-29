fn age(text: &str) -> Result<u32, String> {
    let n: u32 = match text.parse() {
        Ok(n) => n,
        Err(_) => return Err(String::from("it isn't a number")),
    };
    if n > 120 {
        return Err(String::from("nobody is that old"));
    }
    Ok(n)
}

fn main() {
    println!("{:?} {:?} {:?}", age("30"), age("300"), age("thirty"));
    println!("{:?}", "300".parse::<u8>());
}
