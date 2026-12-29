fn larger_integer(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
fn larger_decimal(a: f64, b: f64) -> f64 { if a > b { a } else { b } }
fn larger_string<'a>(a: &'a str, b: &'a str) -> &'a str { if a > b { a } else { b } }

fn main() {
    println!("{} {} {}", larger_integer(7, 9), larger_decimal(2.5, 1.0), larger_string("sun", "sea"));
}
