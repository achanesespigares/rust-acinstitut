struct Cuenta {
    n: u32,
}

impl Iterator for Cuenta {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None
        } else {
            self.n -= 1;
            Some(self.n + 1)
        }
    }
}

fn main() {
    let mut cuenta = Cuenta { n: 2 };
    let a = cuenta.next();
    let b = cuenta.next();
    let c = cuenta.next();
    println!("{a:?} {b:?} {c:?}");
}
