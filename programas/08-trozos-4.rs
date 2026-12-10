fn main() {
    let mut lista = String::from("pan");
    let nota = String::from("hoy");
    lista.push_str(", leche, huevos y una docena de naranjas");
    println!("{nota}: {lista}");
}
