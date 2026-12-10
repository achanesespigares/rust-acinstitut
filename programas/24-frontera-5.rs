pub struct Hucha {
    monedas: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn nueva() -> *mut Hucha {
    Box::into_raw(Box::new(Hucha { monedas: 0 }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mete(h: *mut Hucha, n: u32) {
    unsafe {
        (*h).monedas += n;
    }
}

fn main() {
    let h = nueva();
    unsafe {
        mete(h, 5);
    }
    println!("listo");
}
