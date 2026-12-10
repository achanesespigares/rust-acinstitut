#![allow(dead_code)]
enum Figura {
    Circulo(f64),
    Rectangulo(f64, f64),
}

enum Pago {
    Efectivo,
    Tarjeta { banco: String, cuotas: u8 },
}

enum Simple {
    Efectivo,
    Tarjeta(String),
}

fn cual(figura: Figura) {
    match figura {
        Figura::Rectangulo(a, b) if a == b => println!("Un cuadrado"),
        Figura::Rectangulo(..) => println!("Un rectángulo"),
        Figura::Circulo(_) => println!("Un círculo"),
    }
}

fn como(p: Pago) {
    match &p {
        Pago::Tarjeta { banco, cuotas: 1 } => println!("{banco}, de una vez"),
        Pago::Tarjeta { banco, cuotas } => println!("{banco}, en {cuotas} cuotas"),
        Pago::Efectivo => println!("En efectivo"),
    }
}

fn cobra(p: Simple) {
    let Simple::Tarjeta(banco) = p else {
        println!("Solo se admiten tarjetas");
        return;
    };
    println!("Cobrado con {banco}");
}

fn main() {
    cual(Figura::Rectangulo(2.0, 2.0));
    cual(Figura::Rectangulo(2.0, 3.0));
    cual(Figura::Circulo(1.0));
    como(Pago::Tarjeta { banco: String::from("Visa"), cuotas: 1 });
    como(Pago::Tarjeta { banco: String::from("Visa"), cuotas: 3 });
    como(Pago::Efectivo);
    cobra(Simple::Efectivo);
    cobra(Simple::Tarjeta(String::from("Visa")));
}
