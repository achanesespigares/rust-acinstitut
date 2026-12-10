fn media(notas: &[f64]) -> Option<f64> {
    if notas.is_empty() {
        return None;
    }
    let mut suma = 0.0;
    for n in notas {
        suma += n;
    }
    Some(suma / notas.len() as f64)
}

fn main() {
    println!("{:?} {:?}", media(&[7.0, 9.0]), media(&[]));
}
