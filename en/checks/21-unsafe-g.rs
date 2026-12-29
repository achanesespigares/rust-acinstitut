// exercise 5, fixed
use std::sync::Mutex;
use std::thread;

static SALT: Mutex<i32> = Mutex::new(0);

fn add_salt() {
    *SALT.lock().unwrap() += 1;
}

fn main() {
    let a = thread::spawn(add_salt);
    let b = thread::spawn(add_salt);
    a.join().unwrap();
    b.join().unwrap();
    println!("{}", SALT.lock().unwrap());
}
