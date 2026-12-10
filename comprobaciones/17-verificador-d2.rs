struct Alumno {
    nombre: String,
    nota: i32,
}

fn premia(ana: &mut Alumno) -> &'static str {
    ana.nota += 1;
    "enhorabuena"
}

fn main() {
    let mut ana = Alumno { nombre: String::from("Ana"), nota: 7 };
    let m = premia(&mut ana);
    println!("{} {} {m}", ana.nombre, ana.nota);
}
