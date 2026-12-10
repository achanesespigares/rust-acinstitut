fn main() {
    let palabra = String::from("año");
    let bytes = palabra.len();
    let letras = palabra.chars().count();
    println!("{bytes} bytes y {letras} letras");
}
