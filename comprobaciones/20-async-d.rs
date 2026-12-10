// ejercicio 7
enum Cafe {
    SinEmpezar,
    Calentando,
    Subiendo,
    Terminada,
}

impl Cafe {
    fn pregunta(&mut self) -> Option<i32> {
        match self {
            Cafe::SinEmpezar => {
                println!("pongo el agua");
                *self = Cafe::Calentando;
                None
            }
            Cafe::Calentando => {
                println!("echo el café");
                *self = Cafe::Subiendo;
                None
            }
            Cafe::Subiendo => {
                *self = Cafe::Terminada;
                Some(1)
            }
            Cafe::Terminada => panic!("ya te lo has bebido"),
        }
    }
}

fn main() {
    let mut c = Cafe::SinEmpezar;
    for _ in 0..3 {
        println!("{:?}", c.pregunta());
    }
}
