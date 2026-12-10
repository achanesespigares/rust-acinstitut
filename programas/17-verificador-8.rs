fn main() {
    let mut v = vec![1, 2];
    let (a, b) = v.split_at_mut(1);
    a[0] += 10;
    b[0] += 20;
    println!("{v:?}");
}
