use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let ayudante = thread::spawn(move || {
        let mut suma = 0;
        for n in &v {
            suma += n;
        }
        suma
    });
    let total = ayudante.join().unwrap();
    println!("{total}");
}
