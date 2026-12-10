use std::collections::HashMap;

fn main() {
    let mut cuenta: HashMap<&str, u32> = HashMap::new();
    let texto = "el sol y el mar y el cielo";
    for p in texto.split(' ') {
        *cuenta.entry(p).or_insert(0) += 1;
    }
    println!("{} distintas", cuenta.len());
}
