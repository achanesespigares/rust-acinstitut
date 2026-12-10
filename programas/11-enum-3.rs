enum Pago {
    Efectivo,
    Tarjeta(String),
    Movil(u32),
}

fn main() {
    let visa = String::from("Visa");
    let pagos = [Pago::Efectivo, Pago::Tarjeta(visa), Pago::Movil(600)];
    for p in &pagos {
        match p {
            Pago::Efectivo => println!("En efectivo"),
            Pago::Tarjeta(banco) => {
                println!("Con una {banco}");
            }
            Pago::Movil(numero) => {
                println!("Desde el {numero}");
            }
        }
    }
}
