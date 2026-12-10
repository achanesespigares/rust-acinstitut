enum Tostada {
    SinEmpezar,
    Esperando { panes: i32 },
    Terminada,
}

impl Tostada {
    fn pregunta(&mut self) -> Option<i32> {
        match self {
            Tostada::SinEmpezar => {
                println!("pongo el pan");
                *self = Tostada::Esperando { panes: 2 };
                None
            }
            Tostada::Esperando { panes } => {
                println!("salta el pan");
                let listo = *panes;
                *self = Tostada::Terminada;
                Some(listo)
            }
            Tostada::Terminada => panic!("¡ya está!"),
        }
    }
}

fn main() {
    let mut t = Tostada::SinEmpezar;
    println!("{:?}", t.pregunta());
    println!("{:?}", t.pregunta());
}
