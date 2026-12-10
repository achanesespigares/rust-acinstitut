struct Nodo {
    valor: i32,
    sig: Option<Box<Nodo>>,
}

struct Pila {
    cima: Option<Box<Nodo>>,
}

impl Pila {
    fn pon(&mut self, valor: i32) {
        let antes = self.cima.take();
        let nuevo = Nodo { valor, sig: antes };
        self.cima = Some(Box::new(nuevo));
    }
}

fn main() {
    let mut pila = Pila { cima: None };
    pila.pon(10);
    pila.pon(20);
    if let Some(nodo) = &pila.cima {
        println!("{} {}", nodo.valor, nodo.sig.is_some());
    }
}
