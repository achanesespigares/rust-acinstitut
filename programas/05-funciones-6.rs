fn billete(edad: i32) -> i32 {
    if edad < 4 {
        return 0;
    }
    if edad < 18 {
        return 5;
    }
    10
}

fn main() {
    let precio = billete(12);
    println!("{precio} euros");
}
