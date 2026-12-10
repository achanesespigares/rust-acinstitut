pub fn con_prestamos(a: &mut i32, b: &mut i32) -> i32 {
    *a = 1;
    *b = 2;
    *a
}

pub unsafe fn con_papeles(a: *mut i32, b: *mut i32) -> i32 {
    unsafe {
        *a = 1;
        *b = 2;
        *a
    }
}
