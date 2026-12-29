struct Student {
    age: i32,
    grade: i32,
}

fn raise(grade: &mut i32) {
    *grade += 1;
}

fn main() {
    let mut ana = Student { age: 17, grade: 7 };
    let age = &ana.age;
    raise(&mut ana.grade);
    println!("{age} {}", ana.grade);
}
