struct Alumno {
    edad: i32,
    nota: i32,
}

fn main() {
    let mut ana = Alumno { edad: 17, nota: 7 };
    let edad = &ana.edad;
    let nota = &mut ana.nota;
    *nota += 1;
    println!("{edad} {}", ana.nota);
}
