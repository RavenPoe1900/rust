//! Lección 32 · Testing
//! Rust Book: capítulo 11
//!
//! Tres tipos de test, todos con `cargo test -p testing`:
//!   1. Unitarios    → `#[cfg(test)] mod tests` en el mismo archivo (pueden probar funciones privadas).
//!   2. Integración  → carpeta `tests/` (solo ven la API pública, como un usuario del crate).
//!   3. Doc tests    → bloques de código en los comentarios `///` (¡la documentación se prueba!).
//!
//! Esta lección es una LIBRERÍA (`src/lib.rs`), no un binario, para poder tener tests de integración.

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────

/// Suma dos números.
///
/// Este bloque es un doc test: se compila y ejecuta con `cargo test`.
/// ```
/// assert_eq!(testing::sumar(2, 2), 4);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────

/// Divide dos enteros.
///
/// # Panics
/// Si `b` es 0.
/// ```should_panic
/// testing::dividir(1, 0);
/// ```
pub fn dividir(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("división por cero");
    }
    a / b
}

/// Valida un email de forma muy simple.
/// ```
/// use testing::validar_email;
/// assert!(validar_email("a@b.com").is_ok());
/// assert!(validar_email("sin-arroba").is_err());
/// ```
pub fn validar_email(email: &str) -> Result<(), String> {
    let (usuario, dominio) = email.split_once('@').ok_or("falta @")?;
    if usuario.is_empty() || !dominio.contains('.') {
        return Err(format!("email inválido: {email}"));
    }
    Ok(())
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Inyectar dependencias con traits para poder probar sin efectos reales
// (≈ mocks de Jest, pero sin librería: un struct de prueba implementa el trait).

pub trait Reloj {
    fn hora(&self) -> u32;
}

pub fn saludo_segun_hora(reloj: &impl Reloj) -> &'static str {
    match reloj.hora() {
        5..=11 => "buenos días",
        12..=19 => "buenas tardes",
        _ => "buenas noches",
    }
}

// Función privada: solo los tests unitarios (mismo archivo) pueden probarla.
fn normalizar(s: &str) -> String {
    s.trim().to_lowercase()
}

pub fn mismo_texto(a: &str, b: &str) -> bool {
    normalizar(a) == normalizar(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 🟢 assert!, assert_eq!, assert_ne!
    #[test]
    fn suma_basica() {
        assert_eq!(sumar(2, 3), 5);
        assert_ne!(sumar(2, 3), 6);
        assert!(sumar(-1, 1) == 0, "mensaje personalizado: {} ", sumar(-1, 1));
    }

    // 🟡 tests que esperan un panic
    #[test]
    #[should_panic(expected = "división por cero")]
    fn dividir_por_cero_hace_panic() {
        dividir(10, 0);
    }

    // 🟡 tests que devuelven Result (permiten usar `?`)
    #[test]
    fn email_valido() -> Result<(), String> {
        validar_email("ana@mail.com")?;
        Ok(())
    }

    #[test]
    fn emails_invalidos() {
        for malo in ["", "@a.com", "a@b", "sin"] {
            assert!(validar_email(malo).is_err(), "debería fallar: {malo:?}");
        }
    }

    // 🔴 "mock" con un struct de prueba
    struct RelojFijo(u32);
    impl Reloj for RelojFijo {
        fn hora(&self) -> u32 {
            self.0
        }
    }

    #[test]
    fn saludo_con_reloj_falso() {
        assert_eq!(saludo_segun_hora(&RelojFijo(8)), "buenos días");
        assert_eq!(saludo_segun_hora(&RelojFijo(15)), "buenas tardes");
        assert_eq!(saludo_segun_hora(&RelojFijo(23)), "buenas noches");
    }

    // 🔴 probar una función privada
    #[test]
    fn normaliza() {
        assert_eq!(normalizar("  HoLa "), "hola");
    }

    // 🔴 test lento: se salta salvo con `cargo test -p testing -- --ignored`
    #[test]
    #[ignore = "lento, ejecutar a mano"]
    fn test_lento() {
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}
