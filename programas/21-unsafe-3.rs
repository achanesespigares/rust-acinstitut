fn main() {
    let mut nota = 7;
    let p = &raw mut nota;
    unsafe {
        *p = 8;
    }
    println!("{nota}");
}
