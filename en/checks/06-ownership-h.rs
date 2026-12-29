fn longer(a: String, b: String) -> String {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let t = longer(String::from("sun"), String::from("moon"));
    println!("{t}");
}
