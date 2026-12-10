fn main() {
    let mut v = vec![3, 1, 2];
    v.push(5);
    v.sort();
    let x = v.pop();
    println!("{v:?} {} {x:?}", v.len());
}
