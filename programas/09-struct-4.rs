struct Alumno {
    nombre: String,
    nota: f64,
}

impl Alumno {
    fn aprueba(&self) -> bool {
        self.nota >= 5.0
    }

    fn sube(&mut self, puntos: f64) {
        self.nota += puntos;
    }
}

fn main() {
    let mut luis = Alumno { nombre: String::from("Luis"), nota: 4.5 };
    luis.sube(1.0);
    let si = luis.aprueba();
    println!("¿Aprueba {}? {si}", luis.nombre);
}
