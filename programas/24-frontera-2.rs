unsafe extern "C" {
    safe fn abs(n: i32) -> i32;
}

fn main() {
    let frio = -7;
    let grados = abs(frio);
    println!("{grados}");
}
