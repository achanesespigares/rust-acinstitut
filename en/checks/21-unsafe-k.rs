// section 7: calling an unsafe function
fn main() {
    let v = [7, 8, 9];
    println!("{}", v.get_unchecked(1));
}
