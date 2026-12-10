struct Mezcla {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
struct MezclaC {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    let uno = Mezcla { a: 1, b: 2, c: 3 };
    let dos = MezclaC { a: 1, b: 2, c: 3 };
    println!("{} {}", size_of_val(&uno), size_of_val(&dos));
    println!("{}", uno.a + uno.c + dos.a + dos.c);
    println!("{}", uno.b + dos.b);
}
