fn suma_un(cuanto: i32) -> impl Fn(i32) -> i32 {
    |n| n + cuanto
}

fn main() {
    println!("{}", suma_un(2)(1));
}
