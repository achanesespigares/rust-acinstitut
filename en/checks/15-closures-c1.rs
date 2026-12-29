fn main() {
    let rules = vec![|n: i32| n >= 5, |n: i32| n % 2 == 0];
    println!("{}", rules[1](4));
}
