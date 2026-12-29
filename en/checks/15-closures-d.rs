fn adder(amount: i32) -> impl Fn(i32) -> i32 {
    |n| n + amount
}

fn main() {
    println!("{}", adder(2)(1));
}
