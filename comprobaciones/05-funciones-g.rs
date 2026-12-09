fn fib(n: u32) -> u32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

fn llamadas(n: u32) -> u32 {
    if n < 2 { 1 } else { 1 + llamadas(n - 1) + llamadas(n - 2) }
}

fn main() {
    println!("{} {} {}", fib(10), llamadas(5), llamadas(40));
}
