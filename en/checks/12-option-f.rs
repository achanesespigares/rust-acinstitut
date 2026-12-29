fn main() {
    let grades = [7, 9, 5];
    for i in [1, 8] {
        if let Some(n) = grades.get(i) {
            println!("{n}");
        }
    }
    let n = grades.get(8).expect("the course has nine grades");
    println!("{n}");
}
