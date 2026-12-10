fn primero(v: &mut Vec<i32>) -> &i32 {
    v.push(0);
    &v[0]
}

fn main() {
    let mut v = vec![7];
    let p = primero(&mut v);
    let n = v.len();
    println!("{p} {n}");
}
