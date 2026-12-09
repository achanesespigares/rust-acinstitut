fn main() {
    for n in 6..=7 {
        let clase = if n % 2 == 0 { "par" } else { "impar" };
        println!("{n} {clase}");
    }
}
