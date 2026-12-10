// ejercicio 6: un interruptor mal hecho
fn primero(v: &[i32]) -> i32 {
    unsafe { *v.as_ptr() }
}

fn main() {
    println!("{}", primero(&[7, 8]));
    let nada: Vec<i32> = Vec::new();
    if std::env::args().len() > 9 {
        println!("{}", primero(&nada));
    }
}
