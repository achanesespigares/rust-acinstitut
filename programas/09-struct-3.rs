struct Alumno {
    nombre: String,
    nota: f64,
}

fn aprueba(a: &Alumno) -> bool {
    a.nota >= 5.0
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    if aprueba(&ana) {
        println!("{} aprueba", ana.nombre);
    }
}
