// ejercicio 3, y lo que ocupan dos recetas: en la segunda hay que guardar una lista de mil números
mod cocina;

use cocina::{minutos, pregunta};

async fn paella() {
    let arroz = 400;
    let sal = 2;
    let doble = sal * 2;
    minutos(doble).await;
    println!("{arroz} gramos, lista");
}

async fn mil() {
    let v = [1; 1000];
    minutos(1).await;
    println!("{}", v[999]);
}

fn main() {
    println!("{}", size_of_val(&paella()) < 100);
    println!("{}", size_of_val(&mil()) >= 4000);
    let mut p = Box::pin(paella());
    while pregunta(&mut p).is_pending() {}
}
