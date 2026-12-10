fn main() {
    let s = String::from("abecedario");
    println!("{:?} {:?} {:?} {:?}", &s[0..3], &s[3..], &s[..5], &s[2..2]);
    let libro = String::from("El Quijote");
    println!("{:?} {:?} {:?}", &libro[3..], &libro[..2], &libro[..]);
}
