fn mayor_entero(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
fn mayor_real(a: f64, b: f64) -> f64 { if a > b { a } else { b } }
fn mayor_texto<'a>(a: &'a str, b: &'a str) -> &'a str { if a > b { a } else { b } }

fn main() {
    println!("{} {} {}", mayor_entero(7, 9), mayor_real(2.5, 1.0), mayor_texto("sol", "mar"));
}
