fn es_primo(n: u32) -> bool {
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
        if es_primo(n) {
            println!("{n}");
        }
    }
}
