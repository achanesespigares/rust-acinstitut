struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana") };
    println!("{}", ana.nombre);
}
