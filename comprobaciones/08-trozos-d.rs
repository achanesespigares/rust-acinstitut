fn mayor(notas: &[i32]) -> i32 {
    let mut m = notas[0];
    for n in notas {
        if *n > m {
            m = *n;
        }
    }
    m
}

fn main() {
    println!("{}", mayor(&[7, 9, 4, 6]));
}
