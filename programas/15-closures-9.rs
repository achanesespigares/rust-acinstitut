fn suma_un(cuanto: i32) -> impl Fn(i32) -> i32 {
    move |n| n + cuanto
}

fn main() {
    let mas_dos = suma_un(2);
    let mas_diez = suma_un(10);
    let a = mas_dos(1);
    let b = mas_diez(1);
    println!("{a} {b}");
}
