mod cocina;

use cocina::{minutos, pregunta};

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
    cafe().await;
    tostada().await;
}

fn main() {
    let mut d = Box::pin(desayuno());
    while pregunta(&mut d).is_pending() {}
}
