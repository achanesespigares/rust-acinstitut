// Exercise 3: how many copies of show there are in the program.
fn show<T: std::fmt::Display>(x: T) {
    println!("{x}");
}

fn main() {
    show(3);
    show(4);
    show(2.5);
    show("hello");
    show(String::from("hello"));
}
