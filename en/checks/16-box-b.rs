enum List {
    End,
    Node(i32, Box<List>),
}

use List::{End, Node};

fn how_many(l: &List) -> u32 {
    match l {
        End => 0,
        Node(_, rest) => 1 + how_many(rest),
    }
}

fn last(l: &List) -> Option<i32> {
    match l {
        End => None,
        Node(n, rest) => match **rest {
            End => Some(*n),
            _ => last(rest),
        },
    }
}

fn main() {
    let list = Node(10, Box::new(Node(20, Box::new(End))));
    println!("{} {:?} {:?}", how_many(&list), last(&list), last(&End));
}
