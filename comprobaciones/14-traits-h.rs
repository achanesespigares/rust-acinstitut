trait Grupo {
    fn neutro() -> Self;
    fn opera(&self, otro: &Self) -> Self;
    fn inverso(&self) -> Self;
}

struct Hora(u32);

impl Grupo for Hora {
    fn neutro() -> Hora {
        Hora(0)
    }

    fn opera(&self, otro: &Hora) -> Hora {
        Hora((self.0 + otro.0) % 12)
    }

    fn inverso(&self) -> Hora {
        Hora((12 - self.0) % 12)
    }
}

fn potencia<G: Grupo>(g: &G, n: u32) -> G {
    let mut r = G::neutro();
    for _ in 0..n {
        r = r.opera(g);
    }
    r
}

fn main() {
    let cinco = Hora(5);
    println!("{}", potencia(&cinco, 3).0);
    println!("{}", cinco.inverso().0);
}
