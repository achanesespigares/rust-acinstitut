fn dedica(libro: &String) {
    libro.push_str(", para Ana");
}

fn main() {
    let mio = String::from("El Quijote");
    dedica(&mio);
    println!("{mio}");
}
