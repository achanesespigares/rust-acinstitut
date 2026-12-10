struct Nodo {
    valor: i32,
    sig: Option<Box<Nodo>>,
}

fn invierte(mut lista: Option<Box<Nodo>>) -> Option<Box<Nodo>> {
    let mut hecha = None;
    while let Some(mut nodo) = lista {
        lista = nodo.sig.take();
        nodo.sig = hecha;
        hecha = Some(nodo);
    }
    hecha
}

fn main() {
    let mut lista = None;
    for valor in [3, 2, 1] {
        lista = Some(Box::new(Nodo { valor, sig: lista }));
    }
    let mut p = &invierte(lista);
    while let Some(nodo) = p {
        println!("{}", nodo.valor);
        p = &nodo.sig;
    }
}
