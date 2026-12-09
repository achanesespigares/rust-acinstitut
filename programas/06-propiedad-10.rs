fn main() {
    let llueve = false;
    let paraguas = String::from("negro");
    if llueve {
        let mochila = paraguas;
        println!("{mochila}");
    }
    println!("{paraguas}");
}
