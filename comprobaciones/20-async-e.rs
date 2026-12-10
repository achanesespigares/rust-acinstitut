// ejercicio 8: dos recetas a la vez, a mano
mod cocina;

use cocina::{Receta, minutos, pregunta};
use std::task::Poll;

async fn juntas(a: Receta, b: Receta) {
    let mut faltan = vec![a, b];
    std::future::poll_fn(|contexto| {
        faltan.retain_mut(|r| r.as_mut().poll(contexto).is_pending());
        if faltan.is_empty() { Poll::Ready(()) } else { Poll::Pending }
    })
    .await
}

async fn cafe() {
    println!("pongo el agua");
    minutos(1).await;
    println!("sirvo el café");
}

async fn tostada() {
    println!("pongo el pan");
    minutos(1).await;
    println!("unto la mantequilla");
}

async fn desayuno() {
    juntas(Box::pin(cafe()), Box::pin(tostada())).await;
    println!("a desayunar");
}

fn main() {
    let mut d = Box::pin(desayuno());
    while pregunta(&mut d).is_pending() {}
}
