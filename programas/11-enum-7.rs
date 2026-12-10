#[derive(Debug)]
enum Semaforo {
    Rojo,
    Ambar,
    Verde,
}

impl Semaforo {
    fn siguiente(self) -> Semaforo {
        match self {
            Semaforo::Rojo => Semaforo::Verde,
            Semaforo::Verde => Semaforo::Ambar,
            Semaforo::Ambar => Semaforo::Rojo,
        }
    }
}

fn main() {
    let mut luz = Semaforo::Rojo;
    for _ in 0..3 {
        luz = luz.siguiente();
        println!("{luz:?}");
    }
}
