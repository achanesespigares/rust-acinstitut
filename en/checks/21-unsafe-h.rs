// exercise 6: a badly made light switch
fn first(v: &[i32]) -> i32 {
    unsafe { *v.as_ptr() }
}

fn main() {
    println!("{}", first(&[7, 8]));
    let nothing: Vec<i32> = Vec::new();
    if std::env::args().len() > 9 {
        println!("{}", first(&nothing));
    }
}
