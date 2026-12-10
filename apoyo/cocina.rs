// cocina.rs · lo que hace falta para cocinar sin Tokio
#![allow(dead_code)]      // no todos los programas usan todo

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// Una receta cualquiera, en su sitio del montón.
pub type Receta = Pin<Box<dyn Future<Output = ()>>>;

/// ¿Está ya? La receta avanza todo lo que puede, y contesta.
pub fn pregunta<F: Future + ?Sized>(receta: &mut Pin<Box<F>>) -> Poll<F::Output> {
    let mut contexto = Context::from_waker(Waker::noop());
    receta.as_mut().poll(&mut contexto)
}

/// Algo que tarda: las primeras `n` veces que se le pregunta, todavía no está.
pub async fn minutos(n: u32) {
    for _ in 0..n {
        let mut ha_pasado = false;
        std::future::poll_fn(|_| {
            if ha_pasado {
                return Poll::Ready(());
            }
            ha_pasado = true;
            Poll::Pending
        })
        .await;
    }
}
