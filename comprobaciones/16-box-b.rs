enum Lista {
    Fin,
    Nodo(i32, Box<Lista>),
}

use Lista::{Fin, Nodo};

fn cuantos(l: &Lista) -> u32 {
    match l {
        Fin => 0,
        Nodo(_, resto) => 1 + cuantos(resto),
    }
}

fn ultimo(l: &Lista) -> Option<i32> {
    match l {
        Fin => None,
        Nodo(n, resto) => match **resto {
            Fin => Some(*n),
            _ => ultimo(resto),
        },
    }
}

fn main() {
    let lista = Nodo(10, Box::new(Nodo(20, Box::new(Fin))));
    println!("{} {:?} {:?}", cuantos(&lista), ultimo(&lista), ultimo(&Fin));
}
