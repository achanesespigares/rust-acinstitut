struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    fn square(side: f64) -> Rectangle {
        Rectangle { width: side, height: side }
    }


    fn area(&self) -> f64 {
        self.width * self.height
    }
}

fn main() {
    let r = Rectangle::square(5.0);
    println!("{}", r.area());
}
