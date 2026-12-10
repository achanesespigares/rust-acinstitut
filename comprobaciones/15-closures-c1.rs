fn main() {
    let normas = vec![|n: i32| n >= 5, |n: i32| n % 2 == 0];
    println!("{}", normas[1](4));
}
