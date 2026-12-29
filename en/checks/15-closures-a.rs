fn main() {
    let grades = [7, 2, 4];
    println!("{}", grades.iter().sum::<i32>());
    println!("{}", grades.iter().count());
    println!("{:?}", grades.iter().max());
    println!("{}", grades.iter().any(|n| *n < 5));
    println!("{}", grades.iter().all(|n| *n < 5));
    println!("{:?}", grades.iter().position(|n| *n == 4));
    println!("{:?}", grades.iter().enumerate().collect::<Vec<_>>());
    println!("{:?}", grades.iter().zip(["a", "b", "c"]).collect::<Vec<_>>());
    println!("{:?}", grades.iter().rev().collect::<Vec<_>>());
    println!("{:?}", grades.iter().take(2).collect::<Vec<_>>());
    println!("{:?}", Some(4).map(|n| n * 2));
    let nothing: Option<i32> = None;
    println!("{:?}", nothing.map(|n| n * 2));
    println!("{:?}", Some("7").and_then(|t| t.parse::<i32>().ok()));
    let mut names = ["Marta", "Ana", "Enric"];
    names.sort_by_key(|n| n.len());
    println!("{names:?}");
    println!("{}", grades.iter().fold(0, |total, n| total + n));
    println!("{}", grades.iter().fold(0, |total, _| total + 1));
    let list: Vec<i32> = grades
        .iter()
        .map(|n| n + 1)
        .filter(|n| *n >= 5)
        .collect();
    println!("{list:?}");
}
