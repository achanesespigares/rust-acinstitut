#![allow(dead_code)]
enum W { Si, No }
enum X { Pequeno(u8), Grande(u64) }
enum Y { Nada, Byte(u8) }
enum Z { Nada, Texto(String) }
enum Pago { Efectivo, Tarjeta(String), Movil(u32) }

fn main() {
    println!("W {}", size_of::<W>());
    println!("X {}", size_of::<X>());
    println!("Y {}", size_of::<Y>());
    println!("Z {}", size_of::<Z>());
    println!("Pago {}, String {}", size_of::<Pago>(), size_of::<String>());
}
