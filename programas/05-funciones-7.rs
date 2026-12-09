fn reparte(total: i32, personas: i32) -> (i32, i32) {
    (total / personas, total % personas)
}

fn main() {
    let (tocan, sobran) = reparte(17, 5);
    println!("Tocan {tocan} y sobran {sobran}");
}
