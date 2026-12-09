fn main() {
    let total = 7384;
    let horas = total / 3600;
    let minutos = total % 3600 / 60;
    let segundos = total % 60;
    println!("{horas} h {minutos} min {segundos} s");
}
