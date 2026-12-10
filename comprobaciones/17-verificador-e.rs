struct Alumno {
    nombre: String,
    nota: i32,
}

fn sube(nota: &mut i32) {
    *nota += 1;
}

fn main() {
    let mut ana = Alumno { nombre: String::from("Ana"), nota: 7 };
    let quien = &ana.nombre;
    sube(&mut ana.nota);
    println!("{quien} {}", ana.nota);
}
