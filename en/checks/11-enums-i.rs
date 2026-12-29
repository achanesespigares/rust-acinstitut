#![allow(dead_code)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

enum Payment {
    Cash,
    Card { bank: String, installments: u8 },
}

enum Simple {
    Cash,
    Card(String),
}

fn which(shape: Shape) {
    match shape {
        Shape::Rectangle(a, b) if a == b => println!("A square"),
        Shape::Rectangle(..) => println!("A rectangle"),
        Shape::Circle(_) => println!("A circle"),
    }
}

fn how(p: Payment) {
    match &p {
        Payment::Card { bank, installments: 1 } => println!("{bank}, all at once"),
        Payment::Card { bank, installments } => println!("{bank}, in {installments} installments"),
        Payment::Cash => println!("In cash"),
    }
}

fn charge(p: Simple) {
    let Simple::Card(bank) = p else {
        println!("Cards only");
        return;
    };
    println!("Paid with {bank}");
}

fn main() {
    which(Shape::Rectangle(2.0, 2.0));
    which(Shape::Rectangle(2.0, 3.0));
    which(Shape::Circle(1.0));
    how(Payment::Card { bank: String::from("Visa"), installments: 1 });
    how(Payment::Card { bank: String::from("Visa"), installments: 3 });
    how(Payment::Cash);
    charge(Simple::Cash);
    charge(Simple::Card(String::from("Visa")));
}
