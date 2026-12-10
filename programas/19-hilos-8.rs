use std::sync::Mutex;
use std::thread;

fn main() {
    let sal = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            let mut cucharon = sal.lock().unwrap();
            *cucharon += 1;
        });
        s.spawn(|| {
            let mut cucharon = sal.lock().unwrap();
            *cucharon += 1;
        });
    });
    println!("{}", sal.into_inner().unwrap());
}
