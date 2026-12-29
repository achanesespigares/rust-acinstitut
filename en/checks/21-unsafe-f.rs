// exercise 5: two cooks and the salt, with no ladle
use std::thread;

static mut SALT: i32 = 0;

fn add_salt() {
    unsafe {
        SALT += 1;
    }
}

fn main() {
    let a = thread::spawn(add_salt);
    let b = thread::spawn(add_salt);
    a.join().unwrap();
    b.join().unwrap();
    let salt = unsafe { SALT };
    println!("{salt}");
}
