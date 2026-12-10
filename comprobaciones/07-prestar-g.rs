fn intercambia(a: &mut i32, b: &mut i32) {
    let guarda = *a;
    *a = *b;
    *b = guarda;
}

fn main() {
    let mut x = 1;
    let mut y = 2;
    intercambia(&mut x, &mut y);
    println!("{x} {y}");
}
