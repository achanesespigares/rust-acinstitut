trait Animal {
    fn sound(&self) -> &str;

    fn speak(&self) {
        println!("{0} {0}", self.sound());
    }
}

struct Dog;
struct Cat;

impl Animal for Dog {
    fn sound(&self) -> &str {
        "woof"
    }
}

impl Animal for Cat {
    fn sound(&self) -> &str {
        "meow"
    }
}

fn main() {
    Dog.speak();
    Cat.speak();
}
