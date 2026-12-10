use std::alloc::{Layout, alloc, dealloc};

struct Caja {
    p: *mut i32,
}

impl Caja {
    fn nueva(n: i32) -> Caja {
        let sitio = Layout::new::<i32>();
        // SAFETY: sitio no mide cero, y solo se escribe si lo hay.
        unsafe {
            let p = alloc(sitio) as *mut i32;
            assert!(!p.is_null());
            *p = n;
            Caja { p }
        }
    }

    fn mira(&self) -> &i32 {
        // SAFETY: p es nuestro, y vive hasta el drop.
        unsafe { &*self.p }
    }
}

impl Drop for Caja {
    fn drop(&mut self) {
        let sitio = Layout::new::<i32>();
        // SAFETY: se pidió en nueva, y drop solo pasa una vez.
        unsafe { dealloc(self.p as *mut u8, sitio) }
    }
}

fn main() {
    let c = Caja::nueva(7);
    println!("{}", c.mira());
}
