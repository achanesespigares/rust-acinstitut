struct Alumno {
    edad: i32,
    nota: i32,
}

impl Alumno {
    fn sube(&mut self) {
        self.nota += 1;
    }
}

fn main() {
    let mut ana = Alumno { edad: 17, nota: 7 };
    let edad = &ana.edad;
    ana.sube();
    println!("{edad} {}", ana.nota);
}
