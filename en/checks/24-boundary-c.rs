// section 10 and exercise 1: what the compiler won't let across
struct Mixed {
    a: u8,
    b: u32,
    c: u8,
}

pub extern "C" fn mixed(m: Mixed) -> u32 {
    m.b + (m.a + m.c) as u32
}

pub extern "C" fn greet(name: String, v: Vec<i32>, ok: bool, p: *const u8) -> f64 {
    (name.len() + v.len() + ok as usize + p as usize) as f64
}

fn main() {
    println!("{}", mixed(Mixed { a: 1, b: 2, c: 3 }));
    println!("{}", greet(String::new(), vec![], true, std::ptr::null()));
}
