fn main() {
    let s = String::from("strawberry");
    println!("{:?} {:?} {:?} {:?}", &s[0..3], &s[3..], &s[..5], &s[2..2]);
    let book = String::from("Dr Faustus");
    println!("{:?} {:?} {:?}", &book[3..], &book[..2], &book[..]);
}
