fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sun = String::from("sun");
    let winner;
    {
        let moon = String::from("moon");
        winner = longer(&sun, &moon);
        println!("{winner}");
    }
}
