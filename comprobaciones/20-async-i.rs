// apartado 10: sin clavarla, no se le puede preguntar
use std::task::{Context, Waker};

async fn tostada() {}

fn main() {
    let mut t = tostada();
    let mut contexto = Context::from_waker(Waker::noop());
    let _ = t.poll(&mut contexto);
}
