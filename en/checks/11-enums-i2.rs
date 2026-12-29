enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

fn main() {
    let shape = Shape::Rectangle(2.0, 2.0);
    match shape {
        Shape::Rectangle(a, b) if a == b => println!("A square"),
        Shape::Circle(_) => println!("A circle"),
    }
}
