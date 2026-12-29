fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    for d in 2..n {
        if n % d == 0 {
            return false;
        }
    }
    true
}

fn main() {
    for n in 1..=30 {
        if is_prime(n) {
            println!("{n}");
        }
    }
}
