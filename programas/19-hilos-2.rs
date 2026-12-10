use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let ayudante = thread::spawn(|| {
        println!("{v:?}");
    });
    ayudante.join().unwrap();
}
