// section 3: asking a finished recipe
mod kitchen;

use kitchen::ask;

async fn toast() {}

fn main() {
    let mut t = Box::pin(toast());
    println!("{:?}", ask(&mut t));
    println!("{:?}", ask(&mut t));
}
