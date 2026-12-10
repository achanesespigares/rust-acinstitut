fn main() {
    let mut total = 0;
    let mut suma = |n| total += n;
    suma(7);
    suma(3);
    println!("{total}");
}
