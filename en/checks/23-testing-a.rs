// sections 3 and 5: the module's tests and the example in the documentation, with cargo
/// What a few loaves of bread cost.
///
/// ```
/// assert_eq!(bakery::price(3), 6);
/// ```
pub fn price(loaves: u32) -> u32 {
    loaves * unit()
}

fn unit() -> u32 {
    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_loaves() {
        assert_eq!(price(3), 6);
    }

    #[test]
    fn the_unit() {
        assert_eq!(unit(), 2);
    }
}

fn main() {
    println!("{}", price(3));
}
