fn fib(n: u32) -> u32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

fn calls(n: u32) -> u32 {
    if n < 2 { 1 } else { 1 + calls(n - 1) + calls(n - 2) }
}

fn main() {
    println!("{} {} {}", fib(10), calls(5), calls(40));
}
