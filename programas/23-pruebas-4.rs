fn aprobados(notas: &Vec<i32>) -> usize {
    let mut cuenta = 0;
    for i in 0..notas.len() {
        if (notas[i] >= 5) == true {
            cuenta += 1;
        }
    }
    return cuenta;
}

fn main() {
    let notas = vec![7, 4, 9];
    println!("{}", aprobados(&notas));
}
