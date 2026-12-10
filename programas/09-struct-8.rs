#[derive(Debug, Clone)]
struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    let copia = ana.clone();
    println!("{copia:?}");
    println!("{} y {}", ana.nombre, ana.nota);
}
