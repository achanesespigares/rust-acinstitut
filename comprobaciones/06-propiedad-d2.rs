fn lee(libro: String) {
    println!("Leo {libro}");
}

fn main() {
    let mio = String::from("El Quijote");
    for _ in 1..=2 {
        lee(mio.clone());
    }
}
