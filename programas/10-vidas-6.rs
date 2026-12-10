fn primero<'a>(a: &'a str, b: &str) -> &'a str {
    println!("Descarto {b}");
    a
}

fn main() {
    let sol = String::from("sol");
    let gana;
    {
        let luna = String::from("luna");
        gana = primero(&sol, &luna);
    }
    println!("{gana}");
}
