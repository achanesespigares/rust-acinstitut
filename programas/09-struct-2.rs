struct Alumno {
    nombre: String,
    nota: f64,
}

fn main() {
    let mut ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    ana.nota = 9.0;
    ana.nombre.push_str(" Ruiz");
    println!("{}: {}", ana.nombre, ana.nota);
}
