fn main() {
    println!("{} {} {} {}", (0..5).count(), (0..=5).count(), (1..5).count(), (5..1).count());
    for i in (1..=5).rev() {
        print!("{i} ");
    }
    println!();
}
