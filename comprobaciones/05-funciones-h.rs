fn mcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { mcd(b, a % b) }
}

fn main() {
    println!("{}", mcd(48, 18));
}
