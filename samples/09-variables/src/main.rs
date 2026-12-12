//! Lección 09 · Variables, mut y const
//! Rust Book: capítulo 3.1
//!
//! Ejecutar: cargo run -p variables
//! Tests:    cargo test -p variables

// Constante: tipo obligatorio, nombre en MAYÚSCULAS, valor conocido al compilar.
// Puede escribirse fuera de las funciones y usarse en todo el archivo.
const SEGUNDOS_POR_HORA: u32 = 60 * 60;
const IVA: f64 = 0.21;

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Las variables son INMUTABLES por defecto.
fn basico() {
    let x = 5;
    // x = 6; // ❌ error[E0384]: cannot assign twice to immutable variable `x`
    println!("x = {x}");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// `mut` permite cambiar el valor (pero no el tipo).
fn intermedio() {
    let mut contador = 0;
    println!("contador = {contador}");
    contador += 1; // igual que `contador = contador + 1`
    contador += 1;
    println!("contador = {contador}");

    let mut saldo = 100;
    saldo -= 30;
    saldo *= 2;
    println!("saldo = {saldo}");
    // saldo = "cien"; // ❌ error[E0308]: mismatched types (expected integer, found `&str`)
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Constantes: nombres para valores fijos que se usan en varios sitios.
fn precio_con_iva(precio: f64) -> f64 {
    precio * (1.0 + IVA)
}

fn horas_a_segundos(horas: u32) -> u32 {
    horas * SEGUNDOS_POR_HORA
}

fn avanzado() {
    println!("Una hora tiene {SEGUNDOS_POR_HORA} segundos");
    println!("3 horas = {} segundos", horas_a_segundos(3));
    println!("100 € con IVA = {:.2} €", precio_con_iva(100.0));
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
    fn mut_permite_cambiar() {
        let mut n = 1;
        n += 1;
        n *= 10;
        assert_eq!(n, 20);
    }

    #[test]
    fn constantes() {
        assert_eq!(SEGUNDOS_POR_HORA, 3600);
        assert_eq!(horas_a_segundos(2), 7200);
        assert!((precio_con_iva(100.0) - 121.0).abs() < 1e-9);
    }
}
