fn doble(n: i32) -> i32 {
    n * 2
}

pub fn bonita(n: i32) -> i32 {
    doble(doble(n)) + 1
}

pub fn a_mano(n: i32) -> i32 {
    4 * n + 1
}
