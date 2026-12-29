struct Student {
    name: String,
    grade: f64,
}

fn read(a: &Student) {
    println!("{} {}", a.name, a.grade);
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    let name = ana.name;
    println!("{name}");
    read(&ana);
}
