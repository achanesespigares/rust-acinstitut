struct Alumno {
    nombre: String,
    nota: f64,
}

fn lee(a: &Alumno) {
    println!("{} {}", a.nombre, a.nota);
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    let nombre = ana.nombre;
    println!("{nombre}");
    lee(&ana);
}
