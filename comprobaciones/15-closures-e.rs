fn suma_un(cuanto: i32) -> impl Fn(i32) -> i32 {
    move |n| n + cuanto
}

struct Cuenta {
    n: u32,
}

impl Iterator for Cuenta {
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

fn filtra(notas: &[i32], vale: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut buenas = Vec::new();
    for n in notas {
        if vale(*n) {
            buenas.push(*n);
        }
    }
    buenas
}

fn main() {
    let mas_dos = suma_un(2);
    let cuadrado = |n: i32| n * n;
    println!("{} {}", size_of_val(&mas_dos), size_of_val(&cuadrado));
    println!("{} {}", mas_dos(1), cuadrado(3));
    println!("{:?}", (1..).take(3).collect::<Vec<i32>>());
    for x in (Cuenta { n: 2 }) {
        println!("{x}");
    }
    println!("{}", Cuenta { n: 5 }.map(|n| n * 2).filter(|n| *n > 4).sum::<u32>());
    let notas = [7, 3, 9];
    println!("{:?} {:?} {:?}", filtra(&notas, |n| n >= 5), filtra(&notas, |n| n > 8), filtra(&notas, |n| n % 2 == 0));
}
