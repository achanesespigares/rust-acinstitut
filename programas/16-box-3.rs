fn main() {
    let corte = 5;
    let paso = 2;
    let mut normas: Vec<Box<dyn Fn(i32) -> bool>> = Vec::new();
    normas.push(Box::new(move |n| n >= corte));
    normas.push(Box::new(move |n| n % paso == 0));
    for norma in &normas {
        println!("{}", norma(4));
    }
}
