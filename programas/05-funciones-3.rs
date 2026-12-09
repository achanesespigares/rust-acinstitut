fn aprueba(nota: i32) -> bool {
    nota >= 5
}

fn main() {
    if aprueba(7) {
        println!("Ana aprueba");
    }
    if aprueba(4) {
        println!("Luis aprueba");
    }
}
