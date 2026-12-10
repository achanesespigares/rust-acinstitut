struct Mezcla {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    let m = Mezcla { a: 1, b: 2, c: 3 };
    println!("{} {} {}", m.a, m.b, m.c);
    println!("{} bytes", size_of::<Mezcla>());
}
