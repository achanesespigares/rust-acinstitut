fn shout(text: &mut String) {
    text.push_str("!");
}

fn main() {
    let mut t = String::from("Hello");
    shout(&mut t);
    shout(&mut t);
    shout(&mut t);
    println!("{t}");
}
