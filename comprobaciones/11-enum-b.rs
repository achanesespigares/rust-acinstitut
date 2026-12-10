enum Talla { S, M, L }

fn precio(t: Talla) -> u32 {
    match t {
        Talla::S => 10,
        Talla::M => 12,
    }
}

fn main() {
    println!("{}", precio(Talla::L));
}
