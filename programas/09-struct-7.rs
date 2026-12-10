struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    let nombre = ana.nombre;
    println!("{nombre} tiene un {}", ana.nota);
}
