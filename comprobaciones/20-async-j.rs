// apartado 3: preguntar a una receta terminada
mod cocina;

use cocina::pregunta;

async fn tostada() {}

fn main() {
    let mut t = Box::pin(tostada());
    println!("{:?}", pregunta(&mut t));
    println!("{:?}", pregunta(&mut t));
}
