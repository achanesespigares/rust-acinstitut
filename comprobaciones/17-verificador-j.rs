fn main() {
    let mut v = vec![7];
    v.push(v.len());
    println!("{v:?}");
}
