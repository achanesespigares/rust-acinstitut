struct Alumno {
    edad: i32,
    nota: i32,
}

fn sube(nota: &mut i32) {
    *nota += 1;
}

fn main() {
    let mut ana = Alumno { edad: 17, nota: 7 };
    let edad = &ana.edad;
    sube(&mut ana.nota);
    println!("{edad} {}", ana.nota);
}
