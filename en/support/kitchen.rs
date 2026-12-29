// kitchen.rs · what you need to cook without Tokio
#![allow(dead_code)]      // not every program uses everything

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// Any recipe, in its place on the heap.
pub type Recipe = Pin<Box<dyn Future<Output = ()>>>;

/// Is it ready yet? The recipe moves forward as far as it can, and answers.
pub fn ask<F: Future + ?Sized>(recipe: &mut Pin<Box<F>>) -> Poll<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    recipe.as_mut().poll(&mut context)
}

/// Something that takes time: the first `n` times it's asked, it isn't ready yet.
pub async fn minutes(n: u32) {
    for _ in 0..n {
        let mut has_passed = false;
        std::future::poll_fn(|_| {
            if has_passed {
                return Poll::Ready(());
            }
            has_passed = true;
            Poll::Pending
        })
        .await;
    }
}
