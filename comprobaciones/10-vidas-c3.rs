fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sol = String::from("solecito");
    let gana;
    {
        let luna = String::from("luna");
        gana = mas_largo(&sol, &luna);
    }
    println!("{gana}");
}
