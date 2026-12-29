fn same_initial(a: &str, b: &str) -> bool {
    a[..1] == b[..1]
}

fn main() {
    println!("{}", same_initial("sun", "sat"));
    println!("{}", same_initial("éclair", "eagle"));
}
