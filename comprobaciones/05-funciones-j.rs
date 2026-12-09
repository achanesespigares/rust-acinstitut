fn baja(n: u64) -> u64 {
    if n == 0 { 0 } else { 1 + baja(n - 1) }
}

fn main() {
    println!("{}", baja(10_000_000));
}
