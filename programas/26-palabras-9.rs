fn palabras(texto: &str) -> Vec<String> {
    texto
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
        .map(|p| p.to_lowercase())
        .collect()
}

#[test]
fn una_frase() {
    assert_eq!(palabras("En un lugar de la Mancha").len(), 6);
}

#[test]
fn vacio() {
    assert_eq!(palabras("").len(), 0);
}

#[test]
fn solo_signos() {
    assert_eq!(palabras("¿¡—!?").len(), 0);
}

#[test]
fn tilde() {
    assert_eq!(palabras("¡ÉL!"), ["él"]);
}

#[test]
fn enie() {
    assert_eq!(palabras("SEÑOR"), ["señor"]);
}

#[test]
fn dieresis() {
    assert_eq!(palabras("PINGÜINO"), ["pingüino"]);
}

#[test]
fn guion() {
    assert_eq!(palabras("bien-hecho"), ["bien", "hecho"]);
}

#[test]
fn numero() {
    assert_eq!(palabras("año 1605"), ["año"]);
}

#[test]
fn por() {
    assert_eq!(palabras("3×4").len(), 0);
}
