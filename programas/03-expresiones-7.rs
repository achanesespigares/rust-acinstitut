fn main() {
    let km: u8 = 255;
    let vuelta = km.wrapping_add(1);
    let tope = km.saturating_add(1);
    let quiza = km.checked_add(1);
    println!("{vuelta} {tope} {quiza:?}");
}
