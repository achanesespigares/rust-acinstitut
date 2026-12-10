struct Alumno {
    nombre: String,
    nota: i32,
}

impl Alumno {
    fn sube(&mut self) {
        self.nota += 1;
    }
}

fn main() {
    let mut ana = Alumno {
        nombre: String::from("Ana"),
        nota: 7,
    };
    let quien = &ana.nombre;
    ana.sube();
    println!("{quien} {}", ana.nota);
}
