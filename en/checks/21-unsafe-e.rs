// exercise 4: without the assert
fn split(v: &mut [i32], i: usize) -> (&mut [i32], &mut [i32]) {
    let n = v.len();
    let p = v.as_mut_ptr();
    unsafe {
        let a = std::slice::from_raw_parts_mut(p, i);
        let b = std::slice::from_raw_parts_mut(p.add(i), n - i);
        (a, b)
    }
}

fn main() {
    let mut grades = [5, 6, 7, 8];
    let i = "9".parse().unwrap();
    let (ana, luis) = split(&mut grades, i);
    println!("{} {}", ana.len(), luis.len());
}
