enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

impl Shape {
    fn perimeter(&self) -> f64 {
        match self {
            Shape::Circle(r) => 2.0 * 3.14 * r,
            Shape::Rectangle(a, b) => 2.0 * (a + b),
        }
    }
}

fn main() {
    println!("{}", Shape::Circle(1.0).perimeter());
    println!("{}", Shape::Rectangle(3.0, 4.0).perimeter());
    println!("{} bytes", size_of::<Shape>());
}
