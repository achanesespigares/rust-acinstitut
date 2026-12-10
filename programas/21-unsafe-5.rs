fn main() {
    let p;
    {
        let libro = Box::new(7);
        p = &raw const *libro;
    }
    println!("{}", unsafe { *p });
}
