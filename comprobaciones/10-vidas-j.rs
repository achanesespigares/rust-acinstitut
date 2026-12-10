struct Alumno<'a> {
    nombre: &'a str,
}

impl<'a> Alumno<'a> {
    fn inicial(&self) -> &str {
        &self.nombre[..1]
    }
}

fn main() {
    let ana = Alumno { nombre: "Ana" };
    println!("{}", ana.inicial());
}
