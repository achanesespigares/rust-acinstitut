fn misma_inicial(a: &str, b: &str) -> bool {
    a[..1] == b[..1]
}

fn main() {
    println!("{}", misma_inicial("sol", "sal"));
    println!("{}", misma_inicial("ñu", "nube"));
}
