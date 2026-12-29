fn main() {
    let x: f64 = 0.0 / 0.0;
    println!("{} {} {}", x, x == x, x > 1.0);
    let mut grades = vec![7.5, 9.0, 5.0];
    grades.sort_by(f64::total_cmp);
    println!("{grades:?}");
}
