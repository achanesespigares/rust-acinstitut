struct A {
    a: u8,
    b: u64,
    c: u8,
    d: u32,
}

#[repr(C)]
struct B {
    a: u8,
    b: u64,
    c: u8,
    d: u32,
}

fn main() {
    println!("{} {}", size_of::<A>(), size_of::<B>());
}
