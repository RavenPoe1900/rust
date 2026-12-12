//! Lección 26 · Genéricos
//! Rust Book: capítulos 10.1 y 10.2 (trait bounds)
//!
//! Ejecutar: cargo run -p genericos
//! Tests:    cargo test -p genericos
//!
//! Genérico = código que funciona con muchos tipos (≈ <T> de TS),
//! sin coste en ejecución: el compilador genera una versión por cada tipo usado.

use std::fmt::Display;

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Una función genérica con un trait bound: "cualquier T que se pueda comparar y copiar".
fn mayor<T: PartialOrd + Copy>(lista: &[T]) -> Option<T> {
    let mut max = *lista.first()?;
    for &x in lista {
        if x > max {
            max = x;
        }
    }
    Some(max)
}

fn basico() {
    println!("mayor de enteros: {:?}", mayor(&[3, 9, 2]));
    println!("mayor de letras: {:?}", mayor(&['a', 'z', 'm']));
    println!("mayor de una lista vacía: {:?}", mayor::<i32>(&[]));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Varios genéricos y `where` para escribir los bounds aparte.
fn describir<T, U>(a: T, b: U) -> String
where
    T: Display,
    U: Display + Clone,
{
    format!("{a} y {b}")
}

fn intermedio() {
    println!("{}", describir(1, "dos"));
    println!("{}", describir('x', 3.5));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Structs genéricos, métodos para un tipo concreto y "blanket impl".
#[derive(Debug, PartialEq)]
struct Punto<T> {
    x: T,
    y: T,
}

impl<T: std::ops::Add<Output = T> + Copy> Punto<T> {
    fn suma_coordenadas(&self) -> T {
        self.x + self.y
    }
}

impl Punto<f64> {
    // solo existe para Punto<f64>
    fn distancia_al_origen(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// Blanket impl: implementa `Gritar` para TODO tipo que cumpla Display.
trait Gritar {
    fn gritar(&self) -> String;
}

impl<T: Display> Gritar for T {
    fn gritar(&self) -> String {
        self.to_string().to_uppercase() + "!"
    }
}

fn avanzado() {
    let p = Punto { x: 3.0, y: 4.0 };
    println!("suma = {}, distancia = {}", p.suma_coordenadas(), p.distancia_al_origen());
    println!("punto de enteros: suma = {}", Punto { x: 1, y: 2 }.suma_coordenadas());
    println!("{} {}", "hola".gritar(), 42.gritar());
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
    fn funcion_generica() {
        assert_eq!(mayor(&[3, 9, 2]), Some(9));
        assert_eq!(mayor(&[1.5, -2.0]), Some(1.5));
        assert_eq!(mayor::<u8>(&[]), None);
    }

    #[test]
    fn struct_generico() {
        assert_eq!(Punto { x: 1, y: 2 }.suma_coordenadas(), 3);
        assert_eq!(Punto { x: 3.0, y: 4.0 }.distancia_al_origen(), 5.0);
    }

    #[test]
    fn blanket_impl() {
        assert_eq!("rust".gritar(), "RUST!");
        assert_eq!(7.gritar(), "7!");
    }
}
