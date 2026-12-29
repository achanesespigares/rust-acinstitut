fn go_down(n: u64) -> u64 {
    if n == 0 { 0 } else { 1 + go_down(n - 1) }
}

fn main() {
    println!("{}", go_down(10_000_000));
}
