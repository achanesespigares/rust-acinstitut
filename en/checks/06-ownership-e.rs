fn shout(mut text: String) -> String {
    text.push_str("!");
    text
}

fn main() {
    let t = shout(shout(String::from("Hello")));
    println!("{t}");
}
