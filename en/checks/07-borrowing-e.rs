fn main() {
    let mine = String::from("Dr Faustus");
    let visitor = &mine;
    let gift = mine;
    println!("Looking at {visitor}");
    println!("Giving away {gift}");
}
