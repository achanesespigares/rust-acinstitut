fn main() {
    let a = |n| n % 3 == 0;
    let b = |n| n * n;
    let c = |a, b| if a > b { a } else { b };
    println!("{} {} {}", a(9), b(4), c(3, 8));
    let v = [1, 2, 3, 4];
    let x: Vec<i32> = v.iter().map(|n| n * n).filter(|n| *n > 3).collect();
    println!("{x:?}");
    let precios = [12, 30, 8, 25];
    println!("{}", precios.iter().sum::<i32>());
    println!("{}", precios.iter().filter(|p| **p > 10).count());
    println!("{}", precios.iter().filter(|p| **p > 10).sum::<i32>());
    println!("{:?}", precios.iter().map(|p| p * 2).collect::<Vec<i32>>());
    let nombres = ["Ana", "Luis"];
    let notas = [9, 6];
    for (nombre, nota) in nombres.iter().zip(notas) {
        println!("{nombre}: {nota}");
    }
    let (mut uno, mut dos) = (0, 0);
    let v = [5, 1, 8, 2, 9];
    let x: Vec<i32> = v.iter().map(|n| { uno += 1; n + 1 }).filter(|n| { dos += 1; *n > 5 }).take(2).collect();
    println!("{x:?} {uno} {dos}");
}
