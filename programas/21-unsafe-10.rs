#[derive(Clone)]
struct Caja {
    p: *mut i32,
}

impl Drop for Caja {
    fn drop(&mut self) {
        // SAFETY: cada p tiene una sola dueña... ¿no?
        unsafe { drop(Box::from_raw(self.p)) }
    }
}

fn main() {
    let a = Caja { p: Box::into_raw(Box::new(7)) };
    let b = a.clone();
    println!("{}", a.p == b.p);
}
