// exercise 8: two recipes at once, by hand
mod kitchen;

use kitchen::{Recipe, ask, minutes};
use std::task::Poll;

async fn together(a: Recipe, b: Recipe) {
    let mut remaining = vec![a, b];
    std::future::poll_fn(|context| {
        remaining.retain_mut(|r| r.as_mut().poll(context).is_pending());
        if remaining.is_empty() { Poll::Ready(()) } else { Poll::Pending }
    })
    .await
}

async fn coffee() {
    println!("putting the water on");
    minutes(1).await;
    println!("pouring the coffee");
}

async fn toast() {
    println!("putting the bread in");
    minutes(1).await;
    println!("spreading the butter");
}

async fn breakfast() {
    together(Box::pin(coffee()), Box::pin(toast())).await;
    println!("breakfast is served");
}

fn main() {
    let mut b = Box::pin(breakfast());
    while ask(&mut b).is_pending() {}
}
