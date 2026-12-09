fn main() {
    let ciudad = String::from("Barcelona");
    {
        let calle = String::from("Aribau");
        println!("{calle}, {ciudad}");
    }
    println!("{ciudad}");
}
