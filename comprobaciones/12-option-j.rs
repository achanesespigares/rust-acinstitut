fn busca(quien: &str) -> Option<i32> {
    let a = match quien {
        "Ana" => Some(600),
        _ => None,
    };
    let tel: i32 = a?;
    Some(tel + 1)
}

fn main() {
    println!("{:?} {:?}", busca("Ana"), busca("Eva"));
}
