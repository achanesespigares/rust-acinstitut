fn average(grades: &[f64]) -> Option<f64> {
    if grades.is_empty() {
        return None;
    }
    let mut sum = 0.0;
    for n in grades {
        sum += n;
    }
    Some(sum / grades.len() as f64)
}

fn main() {
    println!("{:?} {:?}", average(&[7.0, 9.0]), average(&[]));
}
