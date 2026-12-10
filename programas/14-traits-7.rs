use std::ops::Add;

struct Punto {
    x: i32,
    y: i32,
}

impl Add for Punto {
    type Output = Punto;

    fn add(self, otro: Punto) -> Punto {
        Punto { x: self.x + otro.x, y: self.y + otro.y }
    }
}

fn main() {
    let a = Punto { x: 1, y: 2 };
    let b = Punto { x: 10, y: 20 };
    let c = a + b;
    println!("({}, {})", c.x, c.y);
}
