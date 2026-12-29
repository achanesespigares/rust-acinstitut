enum Mailbox { Empty, Letter(String) }

fn main() {
    let mailbox = Mailbox::Letter(String::from("Hello"));
    if let Mailbox::Letter(text) = &mailbox {
        println!("{text}");
    }
    if let Mailbox::Empty = mailbox {
        println!("There's nothing");
    }
}
