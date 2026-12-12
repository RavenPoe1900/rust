//! Lección 10 · Tipos básicos: enteros, decimales, bool y char
//! Rust Book: capítulo 3.2
//!
//! Ejecutar: cargo run -p tipos-basicos
//! Tests:    cargo test -p tipos-basicos

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Rust deduce el tipo, pero se puede escribir después de `:` (anotación).
fn basico() {
    let edad: u8 = 30; // u8: entero sin signo, de 0 a 255
    let precio = 9.99; // deducido como f64
    let total: i32 = -42;
    println!("edad = {edad}, precio = {precio}, total = {total}");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Enteros con signo (i8, i16, i32, i64, i128, isize) y sin signo (u8 ... usize).
fn intermedio() {
    let byte: u8 = 255;
    let millon = 1_000_000; // `_` solo sirve para leerlo mejor
    let hex = 0xff; // hexadecimal
    let binario = 0b1010; // binario
    println!("{byte} {millon} {hex} {binario}");
    println!("i32: de {} a {}", i32::MIN, i32::MAX);
    println!("u8:  de {} a {}", u8::MIN, u8::MAX);
    println!("7 / 2 = {} (división entera), 7 % 2 = {} (resto)", 7 / 2, 7 % 2);
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Decimales, booleanos y caracteres.
fn es_vocal(c: char) -> bool {
    c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u'
}

fn avanzado() {
    let decimal: f64 = 2.5;
    println!("7.0 / 2.0 = {}", 7.0 / 2.0);
    println!("0.1 + 0.2 = {} (los decimales no son exactos)", 0.1 + 0.2);
    let activo: bool = true;
    let mayor = 20 >= 18; // una comparación da un bool
    println!("{decimal} {activo} {mayor} {}", !activo);
    let letra: char = 'ñ'; // char: UN carácter, comillas simples
    let cangrejo = '🦀';
    println!("{letra} {cangrejo} ¿'a' es vocal? {} ¿'z'? {}", es_vocal('a'), es_vocal('z'));
}

fn main() {
    println!("── básico ──");
    basico();
    println!("── intermedio ──");
    intermedio();
    println!("── avanzado ──");
    avanzado();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_entera_y_resto() {
        assert_eq!(7 / 2, 3);
        assert_eq!(7 % 2, 1);
        assert_eq!(7.0 / 2.0, 3.5);
    }

    #[test]
    fn limites() {
        assert_eq!(u8::MAX, 255);
        assert_eq!(i8::MIN, -128);
    }

    #[test]
    fn decimales_no_exactos() {
        assert_ne!(0.1 + 0.2, 0.3); // ¡no son iguales!
        assert!((0.1_f64 + 0.2 - 0.3).abs() < 1e-10); // se comparan con un margen
    }

    #[test]
    fn caracteres() {
        assert!(es_vocal('e'));
        assert!(!es_vocal('x'));
    }
}
