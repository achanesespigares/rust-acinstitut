fn larger<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = larger(Point { x: 1, y: 2 }, Point { x: 3, y: 4 });
    println!("{} {}", p.x, p.y);
}
