fn main() {
    let mut v = vec![10, 2, 3];
    let p = &v[0];
    for x in v.iter_mut() {
        *x += p;
    }
    println!("{v:?}");
}
