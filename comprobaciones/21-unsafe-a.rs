// apartado 6: sin unsafe, dos trozos de la misma lista no se pueden prestar a la vez
fn parte(v: &mut [i32], i: usize) -> (&mut [i32], &mut [i32]) {
    (&mut v[..i], &mut v[i..])
}

fn main() {
    let mut notas = [5, 6, 7, 8];
    let (ana, luis) = parte(&mut notas, 2);
    ana[0] = 10;
    luis[0] = 9;
    println!("{notas:?}");
}
