fn swap(a: &mut i32, b: &mut i32) {
    let saved = *a;
    *a = *b;
    *b = saved;
}

fn main() {
    let mut x = 1;
    let mut y = 2;
    swap(&mut x, &mut y);
    println!("{x} {y}");
}
