// section 6: without unsafe, two slices of the same list can't be lent out at once
fn split(v: &mut [i32], i: usize) -> (&mut [i32], &mut [i32]) {
    (&mut v[..i], &mut v[i..])
}

fn main() {
    let mut grades = [5, 6, 7, 8];
    let (ana, luis) = split(&mut grades, 2);
    ana[0] = 10;
    luis[0] = 9;
    println!("{grades:?}");
}
