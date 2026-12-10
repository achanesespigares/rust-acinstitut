// Las funciones de los visualizadores, ejecutadas. Y la caja: C y Python.
fn a_mano(v: &[i32]) -> i32 {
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

fn bonita(v: &[i32]) -> i32 {
    v.iter().copied().take_while(|n| *n >= 0).sum()
}

fn main() {
    for v in [&[][..], &[3, 4, -1, 8], &[-2, 5], &[1, 2, 3]] {
        println!("{v:?} {} {}", a_mano(v), bonita(v));
    }
    println!("{}", (1..=100).sum::<u32>());
    println!("{} {}", size_of::<Option<&i32>>(), size_of::<&i32>());
}
