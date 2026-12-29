fn passing(grades: &[i32]) -> Vec<i32> {
    let mut good = Vec::new();
    for n in grades {
        if *n >= 5 {
            good.push(*n);
        }
    }
    good
}

fn main() {
    println!("{:?}", passing(&[7, 3, 5]));
}
