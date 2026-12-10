fn main() {
    let mut v = vec![7, 9, 5];
    let p = &v[0];
    v.push(4);
    println!("{p}");
}
