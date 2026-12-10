fn main() {
    let x: f64 = 0.0 / 0.0;
    println!("{} {} {}", x, x == x, x > 1.0);
    let mut notas = vec![7.5, 9.0, 5.0];
    notas.sort_by(f64::total_cmp);
    println!("{notas:?}");
}
