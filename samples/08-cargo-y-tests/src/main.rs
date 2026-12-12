//! Lección 08 · Cargo y tests
//!
//! Ejecutar:            cargo run -p cargo-y-tests
//! Con un argumento:    cargo run -p cargo-y-tests -- Ana
//! Tests:               cargo test -p cargo-y-tests
//! Un solo test:        cargo test -p cargo-y-tests suma
//! Optimizado:          cargo run -p cargo-y-tests --release

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Funciones pequeñas y fáciles de probar: reciben datos y devuelven un resultado.
fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

fn saludo(nombre: &str) -> String {
    format!("Hola, {nombre}!")
}

fn basico() {
    println!("2 + 3 = {}", sumar(2, 3));
    println!("{}", saludo("Cargo"));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Una función con varios casos: cada caso merece su comprobación en los tests.
fn es_par(n: i32) -> bool {
    n % 2 == 0
}

fn intermedio() {
    println!("¿4 es par? {}", es_par(4));
    println!("¿7 es par? {}", es_par(7));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Datos desde la terminal: lo que escribes después de `--` llega al programa.
// `cargo run -p cargo-y-tests -- Ana` → saluda a Ana.
// La línea de `args` usa cosas de lecciones posteriores (Vec, iteradores, Option):
// "toma los argumentos, sáltate el primero (el nombre del programa) y quédate con el
// primero que quede; si no hay ninguno, usa \"desconocido\"".
fn avanzado() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let quien = args.first().map(String::as_str).unwrap_or("desconocido");
    println!("{}", saludo(quien));
    if cfg!(debug_assertions) {
        println!("compilado en modo debug (prueba con --release)");
    } else {
        println!("compilado en modo release");
    }
}

fn main() {
    println!("── básico ──");
    basico();
    println!("── intermedio ──");
    intermedio();
    println!("── avanzado ──");
    avanzado();
}

// `#[cfg(test)]`: este módulo solo se compila con `cargo test`.
#[cfg(test)]
mod tests {
    use super::*; // trae las funciones de arriba

    #[test]
    fn suma() {
        assert_eq!(sumar(2, 3), 5);
        assert_eq!(sumar(-1, 1), 0);
    }

    #[test]
    fn saluda() {
        assert_eq!(saludo("Rust"), "Hola, Rust!");
    }

    #[test]
    fn pares_e_impares() {
        assert!(es_par(4)); // `assert!` comprueba que algo es verdadero
        assert!(!es_par(7)); // `!` niega: comprueba que es falso
        assert!(es_par(0));
        assert!(es_par(-2));
    }
}
