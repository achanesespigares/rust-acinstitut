fn main() {
    let mut list = vec![7, 3];
    let first = &list[0];
    println!("{first}");
    list.push(5);
    println!("{list:?}");
}
