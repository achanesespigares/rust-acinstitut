// exercise 7
fn swap(v: &mut [i32], i: usize, j: usize) {
    assert!(i < v.len() && j < v.len());
    let p = v.as_mut_ptr();
    // SAFETY: i and j are inside v, and v is ours for as long as the function lasts.
    unsafe {
        let x = *p.add(i);
        *p.add(i) = *p.add(j);
        *p.add(j) = x;
    }
}

fn main() {
    let mut v = [1, 2, 3];
    swap(&mut v, 0, 2);
    swap(&mut v, 1, 1);
    println!("{v:?}");
}
