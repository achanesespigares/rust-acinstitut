#![allow(dead_code)]
enum Size { S, M, L }

fn price(t: Size) -> u32 {
    match t {
        Size::S => 10,
        Size::M => 12,
        Size::L => 14,
    }
}

fn other(t: Size) -> u32 {
    match t {
        Size::S => 10,
        Size::M => 12,
        _ => 14,
    }
}

fn main() {
    println!("{} {}", price(Size::L), other(Size::L));
}
