fn es_primo(n: u64) -> bool {
    n > 1 && (2..n).all(|d| n % d != 0)
}

fn busca_fallo() -> bool {
    let mut n = 4;
    loop {
        if !(2..n).any(|p| es_primo(p) && es_primo(n - p)) {
            return true;
        }
        n += 2;
    }
}

fn main() {
    let mut x = 5;
    let y = &x;
    if busca_fallo() {
        x = 6;
    }
    println!("{y}");
}
