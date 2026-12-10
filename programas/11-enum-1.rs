enum Semaforo {
    Rojo,
    Ambar,
    Verde,
}

fn main() {
    for luz in [Semaforo::Rojo, Semaforo::Ambar, Semaforo::Verde] {
        match luz {
            Semaforo::Rojo => println!("Para"),
            Semaforo::Ambar => println!("Cuidado"),
            Semaforo::Verde => println!("Pasa"),
        }
    }
}
