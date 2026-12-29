// exercise 8: copying the box is asking for another storage unit
struct MyBox {
    p: *mut i32,
}

impl MyBox {
    fn new(n: i32) -> MyBox {
        MyBox { p: Box::into_raw(Box::new(n)) }
    }

    fn view(&self) -> &i32 {
        // SAFETY: p is ours, and it stays alive until the drop.
        unsafe { &*self.p }
    }
}

impl Clone for MyBox {
    fn clone(&self) -> MyBox {
        MyBox::new(*self.view())
    }
}

impl Drop for MyBox {
    fn drop(&mut self) {
        // SAFETY: it comes from new, and each p has just one owner.
        unsafe { drop(Box::from_raw(self.p)) }
    }
}

fn main() {
    let a = MyBox::new(7);
    let b = a.clone();
    println!("{} {}", a.view(), b.view());
}
