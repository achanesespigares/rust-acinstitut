use std::ops::Add;

fn sum<T: Add<Output = T> + Copy>(list: &[T], zero: T) -> T {
    let mut total = zero;
    for x in list {
        total = total + *x;
    }
    total
}

fn main() {
    println!("{}", sum(&[1, 2, 3], 0));
    println!("{}", sum(&[1.5, 2.5], 0.0));
}
