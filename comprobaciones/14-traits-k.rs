use std::fmt;

impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "una lista")
    }
}

fn main() {
    println!("{}", vec![1]);
}
