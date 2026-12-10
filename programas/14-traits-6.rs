use std::fmt;

struct Alumno {
    nombre: String,
    nota: f64,
}

impl fmt::Display for Alumno {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({})", self.nombre, self.nota)
    }
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    println!("{ana}");
}
