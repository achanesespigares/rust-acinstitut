// ejercicio 7
fn cambia(v: &mut [i32], i: usize, j: usize) {
    assert!(i < v.len() && j < v.len());
    let p = v.as_mut_ptr();
    // SAFETY: i y j están dentro de v, y v es nuestra mientras dure la función.
    unsafe {
        let x = *p.add(i);
        *p.add(i) = *p.add(j);
        *p.add(j) = x;
    }
}

fn main() {
    let mut v = [1, 2, 3];
    cambia(&mut v, 0, 2);
    cambia(&mut v, 1, 1);
    println!("{v:?}");
}
