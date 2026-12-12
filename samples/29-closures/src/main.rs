//! Lección 29 · Closures
//! Rust Book: capítulo 13.1
//!
//! Ejecutar: cargo run -p closures
//! Tests:    cargo test -p closures
//!
//! Closure = función sin nombre, escrita donde se usa, que puede CAPTURAR
//! variables de su alrededor (≈ arrow function de JS).

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
fn basico() {
    let sumar = |a: i32, b: i32| a + b; // los tipos son opcionales casi siempre
    let duplicar = |x| x * 2; // el tipo de `x` se deduce del primer uso
    println!("{} {}", sumar(2, 3), duplicar(21));

    let minimo = 18;
    let es_mayor = |edad: u32| edad >= minimo; // captura `minimo`: una `fn` no podría
    println!("¿20 es mayor? {}", es_mayor(20));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Recibir closures. Según lo que hacen con lo que capturan:
//   Fn     → solo lee      (se puede llamar muchas veces)
//   FnMut  → modifica      (muchas veces, pero necesita `mut`)
//   FnOnce → consume/mueve (solo una vez)
fn aplicar(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn repetir(mut f: impl FnMut(), veces: usize) {
    for _ in 0..veces {
        f();
    }
}

fn consumir(f: impl FnOnce() -> String) -> String {
    f()
}

fn intermedio() {
    println!("aplicar: {}", aplicar(|x| x + 100, 1));

    let mut contador = 0;
    repetir(|| contador += 1, 3);
    println!("contador = {contador}");

    let nombre = String::from("Rust");
    println!("{}", consumir(move || nombre + "!")); // `nombre` se mueve dentro
    // println!("{nombre}"); // ❌ error[E0382]: borrow of moved value: `nombre`
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Devolver una closure (con `move`), closures como comparador, y `fn(...)` frente a `impl Fn`.
fn multiplicador(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor // `move`: la closure se lleva `factor`
}

fn aplicar_puntero(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x) // solo acepta funciones y closures que NO capturan nada
}

fn avanzado() {
    let triple = multiplicador(3);
    println!("triple(7) = {}", triple(7));

    let mut personas = vec![("eva", 35), ("ana", 30), ("luis", 25)];
    personas.sort_by(|a, b| a.0.cmp(b.0)); // ordenar por nombre
    println!("{personas:?}");
    personas.sort_by(|a, b| a.1.cmp(&b.1)); // ordenar por edad
    println!("{personas:?}");

    let extra = 10;
    println!("aplicar_puntero sin captura: {}", aplicar_puntero(|n| n * 2, 5));
    println!("aplicar (impl Fn) con captura: {}", aplicar(|n| n + extra, 5));
    // aplicar_puntero(|n| n + extra, 5); // ❌ expected fn pointer, found closure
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
    fn captura() {
        let base = 10;
        let sumar_base = |x| x + base;
        assert_eq!(sumar_base(5), 15);
    }

    #[test]
    fn fn_fnmut_fnonce() {
        assert_eq!(aplicar(|x| x * x, 4), 16);
        let mut v = Vec::new();
        repetir(|| v.push(1), 3);
        assert_eq!(v.len(), 3);
        let s = String::from("a");
        assert_eq!(consumir(move || s + "b"), "ab");
    }

    #[test]
    fn devolver_closures() {
        let doble = multiplicador(2);
        assert_eq!(doble(21), 42);
        assert_eq!(aplicar_puntero(|n| n - 1, 1), 0);
    }
}
