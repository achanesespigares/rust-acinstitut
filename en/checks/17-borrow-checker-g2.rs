use std::collections::HashMap;

fn find(m: &mut HashMap<i32, String>) -> &mut String {
    m.entry(1).or_insert_with(|| String::from("new"))
}

fn main() {
    let mut m = HashMap::new();
    println!("{}", find(&mut m));
}
