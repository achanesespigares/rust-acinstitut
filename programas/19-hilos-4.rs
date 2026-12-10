use std::thread;

fn suma(trozo: &[i32]) -> i32 {
    trozo.iter().sum()
}

fn main() {
    let v = vec![1, 2, 3, 4];
    let total = thread::scope(|s| {
        let ayudante = s.spawn(|| suma(&v[..2]));
        let mia = suma(&v[2..]);
        mia + ayudante.join().unwrap()
    });
    println!("{total}");
}
