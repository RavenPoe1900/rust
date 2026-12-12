//! Test de integración: cada archivo en `tests/` es un crate aparte que
//! usa la librería como lo haría cualquier usuario (solo la API pública).

use testing::{Reloj, mismo_texto, saludo_segun_hora, sumar};

#[test]
fn api_publica() {
    assert_eq!(sumar(40, 2), 42);
    assert!(mismo_texto(" Rust", "rust "));
}

struct Mediodia;
impl Reloj for Mediodia {
    fn hora(&self) -> u32 {
        12
    }
}

#[test]
fn reloj_desde_fuera() {
    assert_eq!(saludo_segun_hora(&Mediodia), "buenas tardes");
}
