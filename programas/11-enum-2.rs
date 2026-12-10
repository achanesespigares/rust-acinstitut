enum Semaforo {
    Rojo,
    Ambar,
    Verde,
    Apagado,
}

fn main() {
    let luz = Semaforo::Apagado;
    match luz {
        Semaforo::Rojo => println!("Para"),
        Semaforo::Ambar => println!("Cuidado"),
        Semaforo::Verde => println!("Pasa"),
    }
}
