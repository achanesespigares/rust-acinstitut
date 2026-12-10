fn main() {
    let mut mio = String::from("El Quijote");
    let ana = &mut mio;
    let luis = &mut mio;
    ana.push_str(", de Ana");
    luis.push_str(", de Luis");
}
