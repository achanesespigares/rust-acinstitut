struct Student {
    name: &str,
    grade: f64,
}

fn main() {
    let ana = Student { name: "Ana", grade: 8.5 };
    println!("{} {}", ana.name, ana.grade);
}
