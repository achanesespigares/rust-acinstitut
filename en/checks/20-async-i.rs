// section 10: without pinning it, you can't ask it anything
use std::task::{Context, Waker};

async fn toast() {}

fn main() {
    let mut t = toast();
    let mut context = Context::from_waker(Waker::noop());
    let _ = t.poll(&mut context);
}
