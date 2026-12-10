enum Pago {
    Efectivo,
    Tarjeta(String),
}

fn main() {
    let p = Pago::Tarjeta(String::from("Visa"));
    println!("{}", p.0);
}
