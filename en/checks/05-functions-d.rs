fn c() {
    println!("c");
}

fn b() {
    c();
    println!("b");
}

fn a() {
    c();
    b();
    println!("a");
}

fn main() {
    a();
}
