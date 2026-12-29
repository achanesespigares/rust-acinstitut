fn main() {
    let a = |n| n % 3 == 0;
    let b = |n| n * n;
    let c = |a, b| if a > b { a } else { b };
    println!("{} {} {}", a(9), b(4), c(3, 8));
    let v = [1, 2, 3, 4];
    let x: Vec<i32> = v.iter().map(|n| n * n).filter(|n| *n > 3).collect();
    println!("{x:?}");
    let prices = [12, 30, 8, 25];
    println!("{}", prices.iter().sum::<i32>());
    println!("{}", prices.iter().filter(|p| **p > 10).count());
    println!("{}", prices.iter().filter(|p| **p > 10).sum::<i32>());
    println!("{:?}", prices.iter().map(|p| p * 2).collect::<Vec<i32>>());
    let names = ["Ana", "Luis"];
    let grades = [9, 6];
    for (name, grade) in names.iter().zip(grades) {
        println!("{name}: {grade}");
    }
    let (mut one, mut two) = (0, 0);
    let v = [5, 1, 8, 2, 9];
    let x: Vec<i32> = v.iter().map(|n| { one += 1; n + 1 }).filter(|n| { two += 1; *n > 5 }).take(2).collect();
    println!("{x:?} {one} {two}");
}
