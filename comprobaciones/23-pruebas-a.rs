// apartados 3 y 5: las pruebas del módulo y el ejemplo de la documentación, con cargo
/// Lo que cuestan unas barras de pan.
///
/// ```
/// assert_eq!(panaderia::precio(3), 6);
/// ```
pub fn precio(barras: u32) -> u32 {
    barras * unidad()
}

fn unidad() -> u32 {
    2
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tres_barras() {
        assert_eq!(precio(3), 6);
    }

    #[test]
    fn la_unidad() {
        assert_eq!(unidad(), 2);
    }
}

fn main() {
    println!("{}", precio(3));
}
