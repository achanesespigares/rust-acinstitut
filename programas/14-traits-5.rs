trait Saluda {
    fn nombre(&self) -> String;

    fn saluda(&self) {
        println!("Hola, soy {}", self.nombre());
    }
}

struct Persona;
struct Robot;

impl Saluda for Persona {
    fn nombre(&self) -> String {
        String::from("Ana")
    }
}

impl Saluda for Robot {
    fn nombre(&self) -> String {
        String::from("R2")
    }

    fn saluda(&self) {
        println!("Bip bip");
    }
}

fn main() {
    Persona.saluda();
    Robot.saluda();
    println!("{}", Robot.nombre());
}
