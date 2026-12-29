// exercise 7
enum Coffee {
    NotStarted,
    Heating,
    Brewing,
    Finished,
}

impl Coffee {
    fn ask(&mut self) -> Option<i32> {
        match self {
            Coffee::NotStarted => {
                println!("putting the water on");
                *self = Coffee::Heating;
                None
            }
            Coffee::Heating => {
                println!("adding the coffee");
                *self = Coffee::Brewing;
                None
            }
            Coffee::Brewing => {
                *self = Coffee::Finished;
                Some(1)
            }
            Coffee::Finished => panic!("you've already drunk it"),
        }
    }
}

fn main() {
    let mut c = Coffee::NotStarted;
    for _ in 0..3 {
        println!("{:?}", c.ask());
    }
}
