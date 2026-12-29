struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

fn reverse(mut list: Option<Box<Node>>) -> Option<Box<Node>> {
    let mut done = None;
    while let Some(mut node) = list {
        list = node.next.take();
        node.next = done;
        done = Some(node);
    }
    done
}

fn main() {
    let mut list = None;
    for value in [3, 2, 1] {
        list = Some(Box::new(Node { value, next: list }));
    }
    let mut p = &reverse(list);
    while let Some(node) = p {
        println!("{}", node.value);
        p = &node.next;
    }
}
