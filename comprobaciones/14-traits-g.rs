use std::ops::Add;

fn suma<T: Add<Output = T> + Copy>(lista: &[T], cero: T) -> T {
    let mut total = cero;
    for x in lista {
        total = total + *x;
    }
    total
}

fn main() {
    println!("{}", suma(&[1, 2, 3], 0));
    println!("{}", suma(&[1.5, 2.5], 0.0));
}
