mod cocina;

use cocina::{Receta, minutos, pregunta};

async fn cafe() {
    println!("pongo el agua");
    minutos(2).await;
    println!("sirvo el café");
}

async fn tostada() {
    println!("pongo el pan");
    minutos(1).await;
    println!("unto la mantequilla");
}

fn main() {
    let mut recetas: Vec<Receta> =
        vec![Box::pin(cafe()), Box::pin(tostada())];
    while !recetas.is_empty() {
        recetas.retain_mut(|receta| {
            pregunta(receta).is_pending()
        });
    }
}
