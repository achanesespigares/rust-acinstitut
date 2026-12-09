fn main() {
    let borrador = String::from("Querida Ana");
    let carta = borrador.clone();
    drop(borrador);
    println!("{carta}");
}
