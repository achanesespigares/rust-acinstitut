fn largest(grades: &[i32]) -> i32 {
    let mut m = grades[0];
    for n in grades {
        if *n > m {
            m = *n;
        }
    }
    m
}

fn main() {
    println!("{}", largest(&[7, 9, 4, 6]));
}
