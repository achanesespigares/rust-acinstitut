use std::collections::HashSet;

fn suman(lista: &[i32], total: i32) -> Option<(i32, i32)> {
    let mut vistos = HashSet::new();
    for n in lista {
        let falta = total - n;
        if vistos.contains(&falta) {
            return Some((falta, *n));
        }
        vistos.insert(*n);
    }
    None
}

fn main() {
    println!("{:?}", suman(&[3, 8, 5, 4], 9));
    println!("{:?}", suman(&[3, 8, 5, 4], 100));
}
