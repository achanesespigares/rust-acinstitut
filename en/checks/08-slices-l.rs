fn sum(grades: &[i32]) -> i32 {
    let mut total = 0;
    for n in grades {
        total += n;
    }
    total
}

fn main() {
    println!("{}", sum(&[7, 9, 4, 6]));
}
