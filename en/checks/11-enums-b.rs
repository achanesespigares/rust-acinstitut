enum Size { S, M, L }

fn price(t: Size) -> u32 {
    match t {
        Size::S => 10,
        Size::M => 12,
    }
}

fn main() {
    println!("{}", price(Size::L));
}
