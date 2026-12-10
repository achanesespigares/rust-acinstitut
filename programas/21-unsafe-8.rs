fn parte(v: &mut [i32], i: usize) -> (&mut [i32], &mut [i32]) {
    let n = v.len();
    assert!(i <= n);
    let p = v.as_mut_ptr();
    // SAFETY: los dos trozos están dentro de v, y no se pisan.
    unsafe {
        let a = std::slice::from_raw_parts_mut(p, i);
        let b = std::slice::from_raw_parts_mut(p.add(i), n - i);
        (a, b)
    }
}

fn main() {
    let mut notas = [5, 6, 7, 8];
    let (ana, luis) = parte(&mut notas, 2);
    ana[0] = 10;
    luis[0] = 9;
    println!("{notas:?}");
}
