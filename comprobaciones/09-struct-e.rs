struct Cuenta {
    saldo: i32,
}

impl Cuenta {
    fn ingresa(&mut self, euros: i32) {
        self.saldo += euros;
    }

    fn retira(&mut self, euros: i32) -> bool {
        if euros > self.saldo {
            false
        } else {
            self.saldo -= euros;
            true
        }
    }
}

fn main() {
    let mut c = Cuenta { saldo: 50 };
    c.ingresa(20);
    println!("{} {}", c.retira(100), c.saldo);
    println!("{} {}", c.retira(30), c.saldo);
}
