struct Alumno {
    nombre: &str,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: "Ana", nota: 8.5 };
    println!("{} {}", ana.nombre, ana.nota);
}
