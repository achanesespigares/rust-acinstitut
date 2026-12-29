enum Operation {
    Add(f64, f64),
    Subtract(f64, f64),
    Half(f64),
    Double(f64),
}

impl Operation {
    fn calculate(&self) -> f64 {
        match self {
            Operation::Add(a, b) => a + b,
            Operation::Subtract(a, b) => a - b,
            Operation::Half(a) => a / 2.0,
            Operation::Double(a) => a * 2.0,
        }
    }
}

fn main() {
    let list = [
        Operation::Add(3.0, 2.0),
        Operation::Subtract(3.0, 2.0),
        Operation::Half(8.0),
        Operation::Double(5.0),
    ];
    for op in &list {
        println!("{}", op.calculate());
    }
}
