fn saluda(nombre: &str) -> &str {
    let mut s = String::from("Hola, ");
    s.push_str(nombre);
    &s
}

fn main() {
    println!("{}", saluda("Ana"));
}
