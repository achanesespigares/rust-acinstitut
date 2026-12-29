struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

struct Stack {
    top: Option<Box<Node>>,
}

impl Stack {
    fn put(&mut self, value: i32) {
        let before = self.top;
        self.top = Some(Box::new(Node { value, next: before }));
    }
}

fn main() {
    let mut stack = Stack { top: None };
    stack.put(10);
}
