// ejercicios 1, 2 y 4
mod cocina;

use cocina::{Receta, minutos, pregunta};

async fn saluda(n: i32) {
    println!("hola {n}");
}

async fn tres() {
    minutos(3).await;
}

async fn uno_y_dos() {
    minutos(1).await;
    minutos(2).await;
}

async fn nada() {}

fn cuantas(mut receta: Receta) -> u32 {
    let mut n = 1;
    while pregunta(&mut receta).is_pending() {
        n += 1;
    }
    n
}

async fn a() {
    println!("a1");
    minutos(1).await;
    println!("a2");
    minutos(1).await;
    println!("a3");
}

async fn b() {
    println!("b1");
    minutos(3).await;
    println!("b2");
}

fn main() {
    let _a = Box::pin(saluda(1));
    let mut b_ = Box::pin(saluda(2));
    println!("adiós");
    let _ = pregunta(&mut b_);
    println!("{} {} {}", cuantas(Box::pin(tres())), cuantas(Box::pin(uno_y_dos())), cuantas(Box::pin(nada())));
    let mut recetas: Vec<Receta> = vec![Box::pin(a()), Box::pin(b())];
    while !recetas.is_empty() {
        recetas.retain_mut(|r| pregunta(r).is_pending());
    }
}
