// ejercicios 1, 3, 5, 6 y 8
fn bisiesto(anyo: u32) -> bool {
    anyo % 4 == 0 && (anyo % 100 != 0 || anyo % 400 == 0)
}

fn media(notas: &[f64]) -> f64 {
    let mut suma = 0.0;
    for nota in notas {
        suma += nota;
    }
    suma / notas.len() as f64
}

fn primo(n: u32) -> bool {
    n >= 2 && (2..n).all(|d| n % d != 0)
}

fn main() {
    println!("{} {} {}", 7 / 2 == 3, 0.1 + 0.2 == 0.3, "ana" < "luis");
    println!("{}", 0.1 + 0.2);
    println!("{:?}", [1900, 2000, 2023, 2024, 2100].map(bisiesto));
    println!("{} {}", media(&[7.0, 8.0]), media(&[]));
    println!("{}", media(&[]) == f64::NAN);
    println!("{:?}", (0..=41).filter(|n| !primo(n * n + n + 41)).collect::<Vec<u32>>());
    println!("{}", 40 * 40 + 40 + 41 == 41 * 41);
}
