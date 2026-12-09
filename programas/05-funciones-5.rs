fn cuadrado(x: i32) -> i32 {
    x * x
}

fn suma_cuadrados(a: i32, b: i32) -> i32 {
    let s = cuadrado(a);
    let t = cuadrado(b);
    s + t
}

fn main() {
    let r = suma_cuadrados(3, 4);
    println!("{r}");
}
