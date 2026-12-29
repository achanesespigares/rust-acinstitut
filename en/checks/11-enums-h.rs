#![allow(dead_code)]
enum W { Yes, No }
enum X { Small(u8), Big(u64) }
enum Y { Nothing, Byte(u8) }
enum Z { Nothing, Text(String) }
enum Payment { Cash, Card(String), Phone(u32) }

fn main() {
    println!("W {}", size_of::<W>());
    println!("X {}", size_of::<X>());
    println!("Y {}", size_of::<Y>());
    println!("Z {}", size_of::<Z>());
    println!("Payment {}, String {}", size_of::<Payment>(), size_of::<String>());
}
