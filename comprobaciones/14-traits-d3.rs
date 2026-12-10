fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

struct Punto {
    x: i32,
    y: i32,
}

fn main() {
    let p = mayor(Punto { x: 1, y: 2 }, Punto { x: 3, y: 4 });
    println!("{} {}", p.x, p.y);
}
