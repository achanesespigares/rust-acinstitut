fn main() {
    let mut list = vec![7, 3];
    let first = list[0];
    list.push(5);
    println!("{first} {list:?}");
}
