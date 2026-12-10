fn main() {
    let mut mio = String::from("El Quijote");
    let visita = &mio;
    println!("{visita}");
    mio.push_str(", para Ana");
    println!("{mio}");
}
