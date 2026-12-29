fn swap(a: &mut i32, b: &mut i32) {
    let saved = *a;
    *a = *b;
    *b = saved;
}

fn main() {
    let mut x = 1;
    swap(&mut x, &mut x);
    println!("{x}");
}
