struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    let n = &ana.nombre;
    println!("{n} {}", ana.nombre);
}
