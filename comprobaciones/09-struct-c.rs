struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    ana.nota = 9.0;
    println!("{} {}", ana.nombre, ana.nota);
}
