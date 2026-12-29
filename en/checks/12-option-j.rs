fn find(who: &str) -> Option<i32> {
    let a = match who {
        "Ana" => Some(600),
        _ => None,
    };
    let phone: i32 = a?;
    Some(phone + 1)
}

fn main() {
    println!("{:?} {:?}", find("Ana"), find("Eva"));
}
