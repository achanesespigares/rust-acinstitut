struct Alumno {
    nombre: String,
    nota: f64,
}

impl Alumno {
    fn nuevo(nombre: &str) -> Alumno {
        Alumno { nombre: String::from(nombre), nota: 0.0 }
    }
}

fn main() {
    let ana = Alumno::nuevo("Ana");
    println!("{}: {}", ana.nombre, ana.nota);
}
