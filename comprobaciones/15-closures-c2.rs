fn main() {
    let corte = 5;
    let paso = 2;
    let cosas = vec![|n: i32| n >= corte, |n: i32| n % paso == 0];
    println!("{}", cosas[1](4));
}
