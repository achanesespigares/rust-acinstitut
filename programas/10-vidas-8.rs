struct Alumno<'a> {
    nombre: &'a str,
    nota: f64,
}

fn main() {
    let lista = String::from("Ana Luis Eva");
    let ana = Alumno { nombre: &lista[..3], nota: 8.5 };
    drop(lista);
    println!("{}: {}", ana.nombre, ana.nota);
}
