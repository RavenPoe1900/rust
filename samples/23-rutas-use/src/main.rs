//! Lección 23 · Rutas y use
//! Rust Book: capítulos 7.3 y 7.4
//!
//! Ejecutar: cargo run -p rutas-use
//! Tests:    cargo test -p rutas-use

mod geometria {
    pub mod formas {
        pub fn area_circulo(r: f64) -> f64 {
            std::f64::consts::PI * r * r // ruta a la constante π de la librería estándar
        }

        // `super` = el módulo padre (geometria).
        pub fn area_circulo_redondeada(r: f64) -> f64 {
            super::utilidades::redondear(area_circulo(r))
        }
    }

    pub mod utilidades {
        pub fn redondear(x: f64) -> f64 {
            (x * super::FACTOR_DECIMALES).round() / super::FACTOR_DECIMALES
        }
    }

    // `pub(crate)`: visible en todo este crate, pero no fuera de él.
    pub(crate) const FACTOR_DECIMALES: f64 = 100.0;
}

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Rutas: relativa (desde aquí) y absoluta (desde la raíz del crate, `crate::`).
fn basico() {
    println!("relativa: {}", geometria::formas::area_circulo(1.0));
    println!("absoluta: {}", crate::geometria::formas::area_circulo(1.0));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// `super::` sube al módulo padre.
fn intermedio() {
    println!("con super: {}", geometria::formas::area_circulo_redondeada(2.0));
    println!("constante: {}", crate::geometria::FACTOR_DECIMALES);
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// `use` crea atajos; `as` les cambia el nombre; `{ }` trae varias cosas a la vez.
use geometria::formas::{area_circulo, area_circulo_redondeada};
use geometria::utilidades::redondear as r2;
use std::collections::HashMap;

fn avanzado() {
    let a = area_circulo(2.0);
    println!("área = {a}, redondeada = {}", r2(a));
    println!("redondeada directa = {}", area_circulo_redondeada(2.0));
    let mut stock = HashMap::new(); // gracias a `use`, no hace falta std::collections::HashMap::new()
    stock.insert("teclado", 3);
    println!("stock de teclado: {:?}", stock.get("teclado"));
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
    use super::*; // `super` aquí es la raíz del crate

    #[test]
    fn rutas_relativa_y_absoluta_son_lo_mismo() {
        assert_eq!(geometria::formas::area_circulo(3.0), crate::geometria::formas::area_circulo(3.0));
    }

    #[test]
    fn use_y_as() {
        assert_eq!(r2(area_circulo(2.0)), 12.57);
        assert_eq!(area_circulo_redondeada(1.0), r2(area_circulo(1.0)));
    }
}
