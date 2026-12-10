mod cocina;

use cocina::{minutos, pregunta};

async fn tostada() -> i32 {
    println!("pongo el pan");
    let panes = 2;
    minutos(2).await;
    println!("salta el pan");
    panes
}

fn main() {
    let mut t = Box::pin(tostada());
    println!("{:?}", pregunta(&mut t));
    println!("{:?}", pregunta(&mut t));
    println!("{:?}", pregunta(&mut t));
}
