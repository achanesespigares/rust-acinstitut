fn main() {
    println!("{} {} {} {}", size_of::<&str>(), size_of::<String>(), size_of::<[i32; 3]>(), size_of::<&[i32]>());
}
