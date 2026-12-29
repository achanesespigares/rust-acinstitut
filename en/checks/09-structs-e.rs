struct Account {
    balance: i32,
}

impl Account {
    fn deposit(&mut self, euros: i32) {
        self.balance += euros;
    }

    fn withdraw(&mut self, euros: i32) -> bool {
        if euros > self.balance {
            false
        } else {
            self.balance -= euros;
            true
        }
    }
}

fn main() {
    let mut c = Account { balance: 50 };
    c.deposit(20);
    println!("{} {}", c.withdraw(100), c.balance);
    println!("{} {}", c.withdraw(30), c.balance);
}
