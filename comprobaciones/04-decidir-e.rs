fn main() {
    let mut suma = 0;
    for i in 1..=100 {
        if i % 2 == 0 {
            suma += i;
        }
    }
    println!("{suma}");
}
