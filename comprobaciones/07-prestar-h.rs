fn crea() -> &String {
    let s = String::from("hola");
    &s
}

fn main() {
    println!("{}", crea());
}
