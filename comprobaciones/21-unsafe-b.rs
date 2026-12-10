// apartado 5: con -O da otra cosa
#[inline(never)]
fn suma(a: &mut i32, b: &mut i32) -> i32 {
    *a = 1;
    *b = 2;
    *a
}

fn main() {
    let mut x = 0;
    let p = &raw mut x;
    let r = unsafe { suma(&mut *p, &mut *p) };
    println!("{r}");
}
