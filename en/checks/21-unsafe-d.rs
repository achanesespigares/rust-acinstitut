// exercise 3: one too many
fn main() {
    let grades = [7, 8, 9];
    let p = grades.as_ptr();
    for i in 0..=3 {
        let n = unsafe { *p.add(i) };
        if i < 3 {
            println!("{n}");
        } else {
            println!("~ {n}");
        }
    }
}
