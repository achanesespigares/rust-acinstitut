struct Nodo {
    valor: i32,
    sig: Option<Box<Nodo>>,
}

struct Pila {
    cima: Option<Box<Nodo>>,
}

impl Pila {
    fn pon(&mut self, valor: i32) {
        let antes = self.cima;
        self.cima = Some(Box::new(Nodo { valor, sig: antes }));
    }
}

fn main() {
    let mut pila = Pila { cima: None };
    pila.pon(10);
}
