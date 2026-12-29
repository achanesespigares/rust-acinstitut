// section 10: a note that points inside the recipe itself
mod kitchen;

use kitchen::{minutes, ask};

async fn paella() {
    let grams = [400, 2];
    let rice = &grams[0];
    minutes(1).await;
    println!("{rice}");
}

fn main() {
    let mut p = Box::pin(paella());
    while ask(&mut p).is_pending() {}
}
