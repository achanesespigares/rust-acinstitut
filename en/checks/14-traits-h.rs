trait Group {
    fn identity() -> Self;
    fn combine(&self, other: &Self) -> Self;
    fn inverse(&self) -> Self;
}

struct Hour(u32);

impl Group for Hour {
    fn identity() -> Hour {
        Hour(0)
    }

    fn combine(&self, other: &Hour) -> Hour {
        Hour((self.0 + other.0) % 12)
    }

    fn inverse(&self) -> Hour {
        Hour((12 - self.0) % 12)
    }
}

fn power<G: Group>(g: &G, n: u32) -> G {
    let mut r = G::identity();
    for _ in 0..n {
        r = r.combine(g);
    }
    r
}

fn main() {
    let five = Hour(5);
    println!("{}", power(&five, 3).0);
    println!("{}", five.inverse().0);
}
