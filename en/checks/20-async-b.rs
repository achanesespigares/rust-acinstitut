// exercises 1, 2 and 4
mod kitchen;

use kitchen::{Recipe, minutes, ask};

async fn greet(n: i32) {
    println!("hello {n}");
}

async fn three() {
    minutes(3).await;
}

async fn one_and_two() {
    minutes(1).await;
    minutes(2).await;
}

async fn nothing() {}

fn how_many(mut recipe: Recipe) -> u32 {
    let mut n = 1;
    while ask(&mut recipe).is_pending() {
        n += 1;
    }
    n
}

async fn a() {
    println!("a1");
    minutes(1).await;
    println!("a2");
    minutes(1).await;
    println!("a3");
}

async fn b() {
    println!("b1");
    minutes(3).await;
    println!("b2");
}

fn main() {
    let _a = Box::pin(greet(1));
    let mut b_ = Box::pin(greet(2));
    println!("goodbye");
    let _ = ask(&mut b_);
    println!("{} {} {}", how_many(Box::pin(three())), how_many(Box::pin(one_and_two())), how_many(Box::pin(nothing())));
    let mut recipes: Vec<Recipe> = vec![Box::pin(a()), Box::pin(b())];
    while !recipes.is_empty() {
        recipes.retain_mut(|r| ask(r).is_pending());
    }
}
