fn main() {
    let mut s = String::from("hola y adiós");
    let inicio = &s[..4];
    s.clear();
    println!("{inicio}");
}
