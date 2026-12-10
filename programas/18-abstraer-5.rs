fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

pub fn enteros(a: i32, b: i32) -> i32 {
    mayor(a, b)
}

pub fn decimales(a: f64, b: f64) -> f64 {
    mayor(a, b)
}
