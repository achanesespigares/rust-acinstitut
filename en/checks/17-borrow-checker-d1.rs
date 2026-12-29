struct Student {
    name: String,
    grade: i32,
}

fn reward(ana: &mut Student) -> &str {
    ana.grade += 1;
    "congratulations"
}

fn main() {
    let mut ana = Student { name: String::from("Ana"), grade: 7 };
    let m = reward(&mut ana);
    println!("{} {} {m}", ana.name, ana.grade);
}
