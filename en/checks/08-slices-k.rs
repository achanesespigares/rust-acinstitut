fn main() {
    let grades = [7, 9, 4, 6];
    let from = "3".parse().unwrap();
    let slice = &grades[from..9];
    println!("{slice:?}");
}
