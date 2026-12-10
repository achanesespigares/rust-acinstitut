struct Fib {
    a: u64,
    b: u64,
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let sale = self.a;
        self.a = self.b;
        self.b += sale;
        Some(sale)
    }
}

fn main() {
    let fib = Fib { a: 1, b: 1 };
    let suma: u64 = fib.take_while(|n| *n <= 4_000_000).filter(|n| n % 2 == 0).sum();
    println!("{suma}");
}
