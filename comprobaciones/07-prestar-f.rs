fn dedica(libro: &mut String) {
    libro.push_str(", para Ana");
}

fn main() {
    let mio = String::from("Platero");
    dedica(&mut mio);
    println!("{mio}");
}
