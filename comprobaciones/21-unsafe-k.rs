// apartado 7: llamar a una función unsafe
fn main() {
    let v = [7, 8, 9];
    println!("{}", v.get_unchecked(1));
}
