// exercise 3, and what two recipes take up: the second one has to store a list of a thousand numbers
mod kitchen;

use kitchen::{ask, minutes};

async fn paella() {
    let rice = 400;
    let salt = 2;
    let double = salt * 2;
    minutes(double).await;
    println!("{rice} grams, ready");
}

async fn thousand() {
    let v = [1; 1000];
    minutes(1).await;
    println!("{}", v[999]);
}

fn main() {
    println!("{}", size_of_val(&paella()) < 100);
    println!("{}", size_of_val(&thousand()) >= 4000);
    let mut p = Box::pin(paella());
    while ask(&mut p).is_pending() {}
}
