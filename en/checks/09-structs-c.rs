struct Student {
    name: String,
    grade: f64,
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    ana.grade = 9.0;
    println!("{} {}", ana.name, ana.grade);
}
