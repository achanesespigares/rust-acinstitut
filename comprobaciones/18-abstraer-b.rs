// Ejercicio 3: cuántas copias de muestra hay en el programa.
fn muestra<T: std::fmt::Display>(x: T) {
    println!("{x}");
}

fn main() {
    muestra(3);
    muestra(4);
    muestra(2.5);
    muestra("hola");
    muestra(String::from("hola"));
}
