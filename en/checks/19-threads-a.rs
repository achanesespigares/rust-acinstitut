// Section 1: the same program, many times (./program x). And without waiting for the helper.
use std::thread;

fn main() {
    if std::env::args().count() == 1 {
        return;
    }
    let helper = thread::spawn(|| {
        println!("peeling potatoes");
    });
    println!("chopping onions");
    helper.join().unwrap();
    println!("dinner is served");
}
