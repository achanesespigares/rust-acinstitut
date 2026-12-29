fn main() {
    for n in 6..=7 {
        let parity = if n % 2 == 0 { "even" } else { "odd" };
        println!("{n} {parity}");
    }
}
