fn suma(notas: &[i32]) -> i32 {
    let mut total = 0;
    for n in notas {
        total += n;
    }
    total
}

fn main() {
    println!("{}", suma(&[7, 9, 4, 6]));
}
