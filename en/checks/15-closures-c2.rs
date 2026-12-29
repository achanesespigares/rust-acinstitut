fn main() {
    let cutoff = 5;
    let step = 2;
    let things = vec![|n: i32| n >= cutoff, |n: i32| n % step == 0];
    println!("{}", things[1](4));
}
