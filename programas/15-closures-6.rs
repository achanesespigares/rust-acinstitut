fn main() {
    let nombre = String::from("Ana");
    let saluda = move || println!("Hola, {nombre}");
    saluda();
    saluda();
}
