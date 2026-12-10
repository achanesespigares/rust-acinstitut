use std::fs;

fn main() {
    match fs::read_to_string("espana.txt") {
        Ok(texto) => println!("{texto}"),
        Err(e) => println!("No se puede: {e}"),
    }
}
