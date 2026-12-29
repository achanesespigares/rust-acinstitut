// section 2: the MyBox from chapter 21, with a lock
mod my_box {
    pub struct MyBox {
        p: *mut i32,
    }

    impl MyBox {
        pub fn new(n: i32) -> MyBox {
            MyBox { p: Box::into_raw(Box::new(n)) }
        }

        pub fn view(&self) -> &i32 {
            // SAFETY: p is ours, and it lives until the drop.
            unsafe { &*self.p }
        }
    }

    impl Drop for MyBox {
        fn drop(&mut self) {
            // SAFETY: it comes from new, and nobody else can touch it.
            unsafe { drop(Box::from_raw(self.p)) }
        }
    }
}

use my_box::MyBox;

fn main() {
    let mut other = 8;
    let mut c = MyBox::new(7);
    println!("{}", c.view());
    c.p = &raw mut other;
}
