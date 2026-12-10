fn main() {
    let mut mio = String::from("El Quijote");
    let visita = &mio;
    mio.push_str(", para Ana");
    println!("{visita}");
}
