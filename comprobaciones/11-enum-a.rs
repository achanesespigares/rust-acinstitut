#[derive(Debug)]
enum Direccion {
    Norte,
    Sur,
    Este,
    Oeste,
}

impl Direccion {
    fn opuesta(self) -> Direccion {
        match self {
            Direccion::Norte => Direccion::Sur,
            Direccion::Sur => Direccion::Norte,
            Direccion::Este => Direccion::Oeste,
            Direccion::Oeste => Direccion::Este,
        }
    }
}

fn main() {
    println!("{:?}", Direccion::Norte.opuesta());
}
