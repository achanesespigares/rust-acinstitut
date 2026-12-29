enum Tree {
    Empty,
    Branch(Box<Tree>, i32, Box<Tree>),
}

use Tree::{Branch, Empty};

fn insert(a: Tree, x: i32) -> Tree {
    match a {
        Empty => Branch(Box::new(Empty), x, Box::new(Empty)),
        Branch(left, n, right) => {
            if x < n {
                Branch(Box::new(insert(*left, x)), n, right)
            } else {
                Branch(left, n, Box::new(insert(*right, x)))
            }
        }
    }
}

fn show(a: &Tree) {
    if let Branch(left, n, right) = a {
        show(left);
        println!("{n}");
        show(right);
    }
}

fn main() {
    let mut a = Empty;
    for x in [5, 2, 8, 1] {
        a = insert(a, x);
    }
    show(&a);
}
