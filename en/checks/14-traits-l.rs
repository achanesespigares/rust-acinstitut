trait Shape {
    fn area(&self) -> f64;
}

struct Square {
    side: f64,
}

struct Circle {
    radius: f64,
}

struct Nothing;

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.radius * self.radius
    }
}

fn cans(f: &impl Shape) -> f64 {
    f.area() / 8.0
}

fn main() {
    let a = cans(&Square { side: 4.0 });
    let b = cans(&Circle { radius: 2.0 });
    println!("{a} {b} {} {}", size_of::<&dyn Shape>(), size_of::<Nothing>());
}
