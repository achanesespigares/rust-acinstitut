// ejercicio 8: copiar la caja es pedir otro trastero
struct Caja {
    p: *mut i32,
}

impl Caja {
    fn nueva(n: i32) -> Caja {
        Caja { p: Box::into_raw(Box::new(n)) }
    }

    fn mira(&self) -> &i32 {
        // SAFETY: p es nuestro, y sigue vivo hasta el drop.
        unsafe { &*self.p }
    }
}

impl Clone for Caja {
    fn clone(&self) -> Caja {
        Caja::nueva(*self.mira())
    }
}

impl Drop for Caja {
    fn drop(&mut self) {
        // SAFETY: viene de nueva, y cada p tiene una sola dueña.
        unsafe { drop(Box::from_raw(self.p)) }
    }
}

fn main() {
    let a = Caja::nueva(7);
    let b = a.clone();
    println!("{} {}", a.mira(), b.mira());
}
