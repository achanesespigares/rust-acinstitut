fn main() {
    let precio = 2.5;
    let cantidad = 3;
    let total = precio * cantidad as f64;
    let euros = total as i32;
    println!("Son {total}, o sea, {euros} euros y pico");
}
