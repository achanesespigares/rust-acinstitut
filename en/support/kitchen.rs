// cocina.rs · lo que hace falta para cocinar sin Tokio
#![allow(dead_code)]      // no todos los programas usan todo

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// Una receta cualquiera, en su sitio del montón.
pub type Recipe = Pin<Box<dyn Future<Output = ()>>>;

/// ¿Está ya? La receta avanza todo lo que puede, y contesta.
pub fn ask<F: Future + ?Sized>(recipe: &mut Pin<Box<F>>) -> Poll<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    recipe.as_mut().poll(&mut context)
}

/// Algo que tarda: las primeras `n` veces que se le pregunta, todavía no está.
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
