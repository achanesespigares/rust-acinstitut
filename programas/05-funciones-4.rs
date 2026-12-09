fn sube(mut n: i32) {
    n += 1;
    println!("Dentro: {n}");
}

fn main() {
    let n = 5;
    sube(n);
    println!("Fuera: {n}");
}
