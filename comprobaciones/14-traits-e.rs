trait Animal {
    fn sonido(&self) -> &str;

    fn habla(&self) {
        println!("{0} {0}", self.sonido());
    }
}

struct Perro;
struct Gato;

impl Animal for Perro {
    fn sonido(&self) -> &str {
        "guau"
    }
}

impl Animal for Gato {
    fn sonido(&self) -> &str {
        "miau"
    }
}

fn main() {
    Perro.habla();
    Gato.habla();
}
