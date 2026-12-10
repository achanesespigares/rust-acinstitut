struct Alumno {
    nombre: String,
    nota: i32,
}

fn main() {
    let mut ana = Alumno {
        nombre: String::from("Ana"),
        nota: 7,
    };
    let quien = &ana.nombre;
    let cuanto = &mut ana.nota;
    *cuanto += 1;
    println!("{quien} {}", ana.nota);
}
