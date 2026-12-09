fn main() {
    let temperatura = 25;
    let temperatura = temperatura * 9 / 5 + 32;
    println!("{temperatura} grados Fahrenheit");
    {
        let temperatura = "calor";
        println!("Hace {temperatura}");
    }
    println!("{temperatura}");
}
