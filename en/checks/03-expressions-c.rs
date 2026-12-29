fn main() {
    let total = 7384;
    let hours = total / 3600;
    let minutes = total % 3600 / 60;
    let seconds = total % 60;
    println!("{hours} h {minutes} min {seconds} s");
}
