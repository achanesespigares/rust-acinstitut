fn sube(n: &mut i32) {
    *n += 1;
}

fn main() {
    let mut puntos = 5;
    sube(&mut puntos);
    println!("{puntos}");
}
