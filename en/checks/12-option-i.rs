use std::num::ParseIntError;

#[derive(Debug)]
#[allow(dead_code)]
enum Failure {
    NotANumber,
    Negative(i32),
}

impl From<ParseIntError> for Failure {
    fn from(_: ParseIntError) -> Failure {
        Failure::NotANumber
    }
}

fn price(text: &str) -> Result<i32, Failure> {
    let n: i32 = text.parse()?;
    if n < 0 {
        return Err(Failure::Negative(n));
    }
    Ok(n)
}

fn main() {
    println!("{:?} {:?} {:?}", price("25"), price("-3"), price("free"));
}
