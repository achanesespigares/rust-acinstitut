fn saca(notas: &[i32], pos: usize) -> i32 {
    notas[pos]
}

fn main() {
    let notas = [7, 9, 4, 6];
    println!("{}", saca(&notas, 1));
    println!("{}", saca(&notas, 4));
}
