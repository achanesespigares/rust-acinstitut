fn main() {
    let km: u8 = "255".parse().unwrap();
    println!("You've driven {km} km");
    let one_more = km + 1;
    println!("Now you've driven {one_more} km");
}
