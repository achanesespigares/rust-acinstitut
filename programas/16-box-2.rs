enum Lista {
    Fin,
    Nodo(i32, Box<Lista>),
}

use Lista::{Fin, Nodo};

fn suma(l: &Lista) -> i32 {
    match l {
        Fin => 0,
        Nodo(n, resto) => {
            n + suma(resto)
        }
    }
}

fn main() {
    let lista = Nodo(10, Box::new(Nodo(20, Box::new(Fin))));
    println!("{}", suma(&lista));
}
