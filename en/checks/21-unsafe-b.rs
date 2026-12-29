// section 5: with -O it gives something else
#[inline(never)]
fn sum(a: &mut i32, b: &mut i32) -> i32 {
    *a = 1;
    *b = 2;
    *a
}

fn main() {
    let mut x = 0;
    let p = &raw mut x;
    let r = unsafe { sum(&mut *p, &mut *p) };
    println!("{r}");
}
