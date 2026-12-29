fn main() {
    let mine = String::from("Dr Faustus");
    let visitor = &mine;
    println!("Looking at {visitor}");
    let gift = mine;
    println!("Giving away {gift}");
}
