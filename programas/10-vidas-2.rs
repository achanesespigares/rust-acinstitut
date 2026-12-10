fn main() {
    let visita;
    {
        let libro = String::from("El Quijote");
        visita = &libro;
    }
    println!("{visita}");
}
