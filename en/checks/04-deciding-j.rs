fn main() {
    'outer: for a in 1..=9 {
        for b in 1..=9 {
            if a * b == 42 {
                println!("{a} times {b} is 42");
                break 'outer;
            }
        }
    }
}
