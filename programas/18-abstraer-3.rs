pub fn a_mano(v: &[i32]) -> i32 {
    let mut total = 0;
    let mut i = 0;
    while i < v.len() {
        if v[i] < 0 {
            break;
        }
        total += v[i];
        i += 1;
    }
    total
}

pub fn bonita(v: &[i32]) -> i32 {
    v.iter()
        .copied()
        .take_while(|n| *n >= 0)
        .sum()
}
