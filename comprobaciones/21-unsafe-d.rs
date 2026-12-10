// ejercicio 3: uno de más
fn main() {
    let notas = [7, 8, 9];
    let p = notas.as_ptr();
    for i in 0..=3 {
        let n = unsafe { *p.add(i) };
        if i < 3 {
            println!("{n}");
        } else {
            println!("~ {n}");
        }
    }
}
