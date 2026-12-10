fn precio(barras: u32) -> u32 {
    barras * 2
}

#[test]
fn tres_barras() {
    assert_eq!(precio(3), 6);
}
