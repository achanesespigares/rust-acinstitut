#![allow(dead_code)]
enum Talla { S, M, L }

fn precio(t: Talla) -> u32 {
    match t {
        Talla::S => 10,
        Talla::M => 12,
        Talla::L => 14,
    }
}

fn otro(t: Talla) -> u32 {
    match t {
        Talla::S => 10,
        Talla::M => 12,
        _ => 14,
    }
}

fn main() {
    println!("{} {}", precio(Talla::L), otro(Talla::L));
}
