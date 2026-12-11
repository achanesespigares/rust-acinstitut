use std::io;

fn main() {
    loop {
        println!("¿Cuántos años tienes?");
        let mut linea = String::new();
        io::stdin().read_line(&mut linea).expect("no se puede leer el teclado");
        match linea.trim().parse::<u8>() {
            Ok(edad) => {
                println!("El año que viene tendrás {}", edad + 1);
                break;
            }
            Err(motivo) => println!("«{}» no es una edad: {motivo}", linea.trim()),
        }
    }
}
