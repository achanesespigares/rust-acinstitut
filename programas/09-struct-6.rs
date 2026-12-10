struct Alumno {
    nombre: String,
    nota: f64,
}

impl Alumno {
    fn diploma(self) -> String {
        self.nombre
    }
}

fn main() {
    let ana = Alumno { nombre: String::from("Ana"), nota: 8.5 };
    println!("{}", ana.nota);
    let texto = ana.diploma();
    println!("{texto}");
}
