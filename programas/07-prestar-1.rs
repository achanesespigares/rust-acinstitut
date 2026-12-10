fn lee(libro: &String) {
    println!("Leo {libro}");
}

fn main() {
    let mio = String::from("El Quijote");
    lee(&mio);
    println!("{mio} sigue siendo mío");
}
