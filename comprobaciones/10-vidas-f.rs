struct Cita<'a> {
    texto: &'a str,
    autor: &'a str,
}

fn muestra(c: &Cita) {
    println!("«{}», {}", c.texto, c.autor);
}

fn main() {
    let c = Cita { texto: "Solo sé que no sé nada", autor: "Sócrates" };
    muestra(&c);
}
