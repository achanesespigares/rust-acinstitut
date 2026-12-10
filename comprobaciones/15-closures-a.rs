fn main() {
    let notas = [7, 2, 4];
    println!("{}", notas.iter().sum::<i32>());
    println!("{}", notas.iter().count());
    println!("{:?}", notas.iter().max());
    println!("{}", notas.iter().any(|n| *n < 5));
    println!("{}", notas.iter().all(|n| *n < 5));
    println!("{:?}", notas.iter().position(|n| *n == 4));
    println!("{:?}", notas.iter().enumerate().collect::<Vec<_>>());
    println!("{:?}", notas.iter().zip(["a", "b", "c"]).collect::<Vec<_>>());
    println!("{:?}", notas.iter().rev().collect::<Vec<_>>());
    println!("{:?}", notas.iter().take(2).collect::<Vec<_>>());
    println!("{:?}", Some(4).map(|n| n * 2));
    let nada: Option<i32> = None;
    println!("{:?}", nada.map(|n| n * 2));
    println!("{:?}", Some("7").and_then(|t| t.parse::<i32>().ok()));
    let mut nombres = ["Marta", "Ana", "Enric"];
    nombres.sort_by_key(|n| n.len());
    println!("{nombres:?}");
    println!("{}", notas.iter().fold(0, |total, n| total + n));
    println!("{}", notas.iter().fold(0, |total, _| total + 1));
    let lista: Vec<i32> = notas
        .iter()
        .map(|n| n + 1)
        .filter(|n| *n >= 5)
        .collect();
    println!("{lista:?}");
}
