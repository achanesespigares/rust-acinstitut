enum Arbol {
    Nada,
    Rama(Box<Arbol>, i32, Box<Arbol>),
}

use Arbol::{Nada, Rama};

fn mete(a: Arbol, x: i32) -> Arbol {
    match a {
        Nada => Rama(Box::new(Nada), x, Box::new(Nada)),
        Rama(izq, n, der) => {
            if x < n {
                Rama(Box::new(mete(*izq, x)), n, der)
            } else {
                Rama(izq, n, Box::new(mete(*der, x)))
            }
        }
    }
}

fn lee(a: &Arbol) {
    if let Rama(izq, n, der) = a {
        lee(izq);
        println!("{n}");
        lee(der);
    }
}

fn main() {
    let mut a = Nada;
    for x in [5, 2, 8, 1] {
        a = mete(a, x);
    }
    lee(&a);
}
