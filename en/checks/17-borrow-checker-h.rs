fn is_prime(n: u64) -> bool {
    n > 1 && (2..n).all(|d| n % d != 0)
}

fn find_counterexample() -> bool {
    let mut n = 4;
    loop {
        if !(2..n).any(|p| is_prime(p) && is_prime(n - p)) {
            return true;
        }
        n += 2;
    }
}

fn main() {
    let mut x = 5;
    let y = &x;
    if find_counterexample() {
        x = 6;
    }
    println!("{y}");
}
