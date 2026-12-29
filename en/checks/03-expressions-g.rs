fn main() {
    println!("{} {} {}", (3 - 9) % 7, (3_i32 - 9).rem_euclid(7), -7 / 2);
    println!("{} {}", -7 % 3, (-7_i32).rem_euclid(3));
}
