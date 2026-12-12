//! Lección 21 · Manejo de errores
//! Rust Book: capítulo 9
//!
//! Dos tipos de errores:
//!   - Irrecuperables → `panic!` (bug del programa; termina el hilo).
//!   - Recuperables   → `Result<T, E>` = Ok(valor) | Err(error).
//!
//! No hay excepciones ni try/catch: los errores son VALORES que se devuelven.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
fn basico() {
    // Result se maneja con match, igual que Option.
    match "42".parse::<i32>() {
        Ok(n) => println!("número: {n}"),
        Err(e) => println!("error: {e}"),
    }
    match "abc".parse::<i32>() {
        Ok(n) => println!("número: {n}"),
        Err(e) => println!("error: {e}"), // "invalid digit found in string"
    }

    // unwrap/expect: "estoy seguro de que es Ok; si no, panic".
    // Úsalos en prototipos y tests, no en código de producción.
    let n: i32 = "7".parse().expect("debería ser un número");
    println!("expect: {n}");
    // panic!("esto termina el programa");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// El operador `?`: si es Err, lo devuelve de inmediato; si es Ok, extrae el valor.
// Equivale a: `match x { Ok(v) => v, Err(e) => return Err(e.into()) }`
fn sumar_textos(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?;
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}

// Convertir entre Option y Result, y transformar errores.
fn buscar_precio(producto: &str) -> Result<u32, String> {
    let precios = [("pan", 100), ("leche", 250)];
    precios
        .iter()
        .find(|(nombre, _)| *nombre == producto)
        .map(|(_, precio)| *precio)
        .ok_or(format!("producto '{producto}' no existe")) // Option → Result
}

fn intermedio() {
    println!("{:?}", sumar_textos("2", " 3 "));
    println!("{:?}", sumar_textos("2", "x"));
    println!("{:?}", buscar_precio("pan"));
    println!("{:?}", buscar_precio("café"));
    // Combinadores
    let doble = sumar_textos("1", "1").map(|n| n * 2);
    let por_defecto = sumar_textos("x", "1").unwrap_or(0);
    let mensaje = sumar_textos("x", "1").map_err(|e| format!("falló: {e}"));
    println!("{doble:?} {por_defecto} {mensaje:?}");
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Tipo de error propio: un enum con todos los fallos posibles del dominio.
#[derive(Debug, PartialEq)]
enum ErrorEdad {
    Vacia,
    NoNumerica(ParseIntError),
    FueraDeRango(u32),
}

// Display = mensaje para el usuario.
impl fmt::Display for ErrorEdad {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorEdad::Vacia => write!(f, "la edad está vacía"),
            ErrorEdad::NoNumerica(e) => write!(f, "la edad no es un número: {e}"),
            ErrorEdad::FueraDeRango(n) => write!(f, "edad fuera de rango: {n}"),
        }
    }
}

// Error = integra con el ecosistema (`Box<dyn Error>`, `source()`...).
impl Error for ErrorEdad {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErrorEdad::NoNumerica(e) => Some(e),
            _ => None,
        }
    }
}

// From permite que `?` convierta ParseIntError → ErrorEdad automáticamente.
impl From<ParseIntError> for ErrorEdad {
    fn from(e: ParseIntError) -> Self {
        ErrorEdad::NoNumerica(e)
    }
}

fn parsear_edad(texto: &str) -> Result<u32, ErrorEdad> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(ErrorEdad::Vacia);
    }
    let edad: u32 = texto.parse()?; // ← usa From automáticamente
    if edad > 150 {
        return Err(ErrorEdad::FueraDeRango(edad));
    }
    Ok(edad)
}

// `Box<dyn Error>`: "cualquier error". Práctico en main y en prototipos.
// En proyectos reales se usan los crates `thiserror` (librerías) y `anyhow` (apps).
fn avanzado() -> Result<(), Box<dyn Error>> {
    for entrada in ["30", "", "abc", "200"] {
        match parsear_edad(entrada) {
            Ok(e) => println!("'{entrada}' → {e}"),
            Err(e) => println!("'{entrada}' → ERROR: {e} (causa: {:?})", e.source().map(|s| s.to_string())),
        }
    }
    let edad = parsear_edad("45")?; // en main, `?` también funciona
    println!("edad final: {edad}");
    Ok(())
}

// main puede devolver Result: si es Err, imprime el error y sale con código 1.
fn main() -> Result<(), Box<dyn Error>> {
    println!("── básico ──");
    basico();
    println!("── intermedio ──");
    intermedio();
    println!("── avanzado ──");
    avanzado()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operador_interrogacion() {
        assert_eq!(sumar_textos("2", "3"), Ok(5));
        assert!(sumar_textos("a", "3").is_err());
    }

    #[test]
    fn option_a_result() {
        assert_eq!(buscar_precio("leche"), Ok(250));
        assert_eq!(buscar_precio("x"), Err("producto 'x' no existe".to_string()));
    }

    #[test]
    fn error_propio() {
        assert_eq!(parsear_edad(" 20 "), Ok(20));
        assert_eq!(parsear_edad(""), Err(ErrorEdad::Vacia));
        assert_eq!(parsear_edad("999"), Err(ErrorEdad::FueraDeRango(999)));
        assert!(matches!(parsear_edad("x"), Err(ErrorEdad::NoNumerica(_))));
        assert_eq!(ErrorEdad::Vacia.to_string(), "la edad está vacía");
    }

    // Un test también puede devolver Result y usar `?`.
    #[test]
    fn test_con_result() -> Result<(), ErrorEdad> {
        let e = parsear_edad("18")?;
        assert_eq!(e, 18);
        Ok(())
    }
}
