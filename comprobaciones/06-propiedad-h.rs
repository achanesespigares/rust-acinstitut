fn mas_largo(a: String, b: String) -> String {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let t = mas_largo(String::from("sol"), String::from("luna"));
    println!("{t}");
}
