// exercises 1, 3, 5, 6 and 8
fn leap(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn average(grades: &[f64]) -> f64 {
    let mut sum = 0.0;
    for grade in grades {
        sum += grade;
    }
    sum / grades.len() as f64
}

fn is_prime(n: u32) -> bool {
    n >= 2 && (2..n).all(|d| n % d != 0)
}

fn main() {
    println!("{} {} {}", 7 / 2 == 3, 0.1 + 0.2 == 0.3, "ana" < "luis");
    println!("{}", 0.1 + 0.2);
    println!("{:?}", [1900, 2000, 2023, 2024, 2100].map(leap));
    println!("{} {}", average(&[7.0, 8.0]), average(&[]));
    println!("{}", average(&[]) == f64::NAN);
    println!("{:?}", (0..=41).filter(|n| !is_prime(n * n + n + 41)).collect::<Vec<u32>>());
    println!("{}", 40 * 40 + 40 + 41 == 41 * 41);
}
