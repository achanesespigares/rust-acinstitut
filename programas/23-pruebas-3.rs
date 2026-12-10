struct Hucha {
    monedas: u32,
}

impl Hucha {
    fn saca(&mut self, n: u32) {
        assert!(n <= self.monedas);
        self.monedas -= n;
    }
}

#[test]
fn saca_dos() {
    let mut h = Hucha { monedas: 5 };
    h.saca(2);
    assert_eq!(h.monedas, 3);
}

#[test]
#[should_panic]
fn no_hay_tanto() {
    let mut h = Hucha { monedas: 5 };
    h.saca(6);
}
