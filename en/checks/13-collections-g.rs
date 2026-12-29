use std::collections::HashSet;

fn add_up_to(list: &[i32], total: i32) -> Option<(i32, i32)> {
    let mut seen = HashSet::new();
    for n in list {
        let missing = total - n;
        if seen.contains(&missing) {
            return Some((missing, *n));
        }
        seen.insert(*n);
    }
    None
}

fn main() {
    println!("{:?}", add_up_to(&[3, 8, 5, 4], 9));
    println!("{:?}", add_up_to(&[3, 8, 5, 4], 100));
}
