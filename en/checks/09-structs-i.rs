struct Student {
    name: String,
    grade: f64,
}

fn main() {
    let ana = Student { name: String::from("Ana") };
    println!("{}", ana.name);
}
