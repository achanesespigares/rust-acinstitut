fn main() {
    'fuera: for a in 1..=9 {
        for b in 1..=9 {
            if a * b == 42 {
                println!("{a} por {b} son 42");
                break 'fuera;
            }
        }
    }
}
