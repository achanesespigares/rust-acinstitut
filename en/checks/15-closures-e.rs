fn adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |n| n + amount
}

struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None
        } else {
            self.n -= 1;
            Some(self.n + 1)
        }
    }
}

fn filter(grades: &[i32], accepts: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut good = Vec::new();
    for n in grades {
        if accepts(*n) {
            good.push(*n);
        }
    }
    good
}

fn main() {
    let plus_two = adder(2);
    let square = |n: i32| n * n;
    println!("{} {}", size_of_val(&plus_two), size_of_val(&square));
    println!("{} {}", plus_two(1), square(3));
    println!("{:?}", (1..).take(3).collect::<Vec<i32>>());
    for x in (Countdown { n: 2 }) {
        println!("{x}");
    }
    println!("{}", Countdown { n: 5 }.map(|n| n * 2).filter(|n| *n > 4).sum::<u32>());
    let grades = [7, 3, 9];
    println!("{:?} {:?} {:?}", filter(&grades, |n| n >= 5), filter(&grades, |n| n > 8), filter(&grades, |n| n % 2 == 0));
}
