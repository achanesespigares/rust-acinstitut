#[derive(PartialEq)]
struct Punto {
    x: i32,
    y: i32,
}

fn main() {
    let a = Punto { x: 1, y: 2 };
    let b = Punto { x: 1, y: 2 };
    println!("{}", a == b);
}
