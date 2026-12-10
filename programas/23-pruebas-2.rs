fn precio(barras: u32) -> u32 {
    barras * 2
}

#[test]
fn ninguna() {
    assert_eq!(precio(0), 0);
}

#[test]
fn una() {
    assert_eq!(precio(1), 2);
}

#[test]
fn tres() {
    assert_eq!(precio(3), 6);
}

#[test]
fn cien() {
    assert_eq!(precio(100), 200);
}
