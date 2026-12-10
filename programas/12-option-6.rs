fn main() {
    let bien = "42".parse::<i32>();
    let mal = "4z".parse::<i32>();
    match mal {
        Ok(n) => println!("Es el {n}"),
        Err(motivo) => println!("No vale: {motivo}"),
    }
    println!("{bien:?}");
}
