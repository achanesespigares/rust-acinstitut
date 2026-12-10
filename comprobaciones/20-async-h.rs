// apartado 10: una nota que señala dentro de la propia receta
mod cocina;

use cocina::{minutos, pregunta};

async fn paella() {
    let gramos = [400, 2];
    let arroz = &gramos[0];
    minutos(1).await;
    println!("{arroz}");
}

fn main() {
    let mut p = Box::pin(paella());
    while pregunta(&mut p).is_pending() {}
}
