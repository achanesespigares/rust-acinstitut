fn main() {
    let mut nota = 7;
    let p = &raw mut nota;
    *p = 8;
    println!("{nota}");
}
