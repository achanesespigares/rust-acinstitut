fn main() {
    let sala: Option<i32> = Some(21);
    let patio: Option<i32> = None;
    let a = sala.unwrap_or(0);
    let b = patio.unwrap_or(0);
    println!("Sala, {a} grados; patio, {b} grados");
}
