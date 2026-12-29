struct Student {
    name: String,
    grade: f64,
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    let n = ana.grade;
    println!("{} {n}", ana.name);
}
