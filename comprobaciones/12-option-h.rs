fn main() {
    println!("Option<bool> {}", size_of::<Option<bool>>());
    println!("Option<Option<bool>> {}", size_of::<Option<Option<bool>>>());
    println!("i32 {}, Option<i32> {}", size_of::<i32>(), size_of::<Option<i32>>());
    println!("&i32 {}, Option<&i32> {}", size_of::<&i32>(), size_of::<Option<&i32>>());
    let nada: Option<&i32> = None;
    let bytes: usize = unsafe { std::mem::transmute(nada) };
    println!("{bytes:016x}");
}
