struct Student<'a> {
    name: &'a str,
}

impl<'a> Student<'a> {
    fn initial(&self) -> &str {
        &self.name[..1]
    }
}

fn main() {
    let ana = Student { name: "Ana" };
    println!("{}", ana.initial());
}
