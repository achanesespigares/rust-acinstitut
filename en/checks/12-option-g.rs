use std::num::ParseIntError;

fn total(texts: &[&str]) -> Result<i32, ParseIntError> {
    let mut sum = 0;
    for t in texts {
        let n: i32 = t.parse()?;
        sum += n;
    }
    Ok(sum)
}

fn main() {
    println!("{:?}", total(&["3", "4", "5"]));
    println!("{:?}", total(&["3", "x", "5"]));
}
