fn dedica(libro: &mut String) {
    libro.push_str(", para Ana");
}

fn main() {
    let mut mio = String::from("El Quijote");
    dedica(&mut mio);
    println!("{mio}");
}
