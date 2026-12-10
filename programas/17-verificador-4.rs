fn main() {
    let mut x = 5;
    let y = &x;
    let obras = false;
    if obras {
        x = 6;
    }
    println!("{x} {y}");
}
