//! Lección 22 · Módulos y visibilidad
//! Rust Book: capítulos 7.1 y 7.2
//!
//! Ejecutar: cargo run -p modulos
//! Tests:    cargo test -p modulos
//!
//! - Crate  = el programa o librería completo (el armario).
//! - Módulo = un grupo con nombre dentro del crate (un cajón), creado con `mod`.
//! - Todo es PRIVADO por defecto; `pub` lo hace público.

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Un módulo en el mismo archivo. Desde fuera se usa con `modulo::funcion`.
mod saludos {
    pub fn hola(nombre: &str) -> String {
        format!("Hola, {nombre}")
    }

    pub fn adios(nombre: &str) -> String {
        format!("Adiós, {nombre}")
    }
}

fn basico() {
    println!("{}", saludos::hola("Ana"));
    println!("{}", saludos::adios("Ana"));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Lo que no lleva `pub` solo se puede usar dentro de su módulo.
mod banco {
    const COMISION: u32 = 2; // privada

    fn aplicar_comision(cantidad: u32) -> u32 {
        cantidad + COMISION // privada: detalle interno
    }

    pub fn coste_transferencia(cantidad: u32) -> u32 {
        aplicar_comision(cantidad) // lo público puede usar lo privado
    }
}

fn intermedio() {
    println!("transferir 100 cuesta {}", banco::coste_transferencia(100));
    // banco::aplicar_comision(100); // ❌ error[E0603]: function `aplicar_comision` is private
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Módulos dentro de módulos: hace falta `pub` en CADA nivel de la ruta.
mod tienda {
    pub mod caja {
        pub fn cobrar(total: u32) -> String {
            format!("cobrados {total} €")
        }
    }

    pub mod almacen {
        pub fn hay_stock(unidades: u32) -> bool {
            unidades > 0
        }
    }
}

fn avanzado() {
    println!("{}", tienda::caja::cobrar(30));
    println!("¿hay stock de 0 unidades? {}", tienda::almacen::hay_stock(0));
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
    fn modulo_en_linea() {
        assert_eq!(saludos::hola("x"), "Hola, x");
    }

    // `tests` y `banco` son módulos hermanos (los dos cuelgan de la raíz).
    // Lo privado de `banco` solo se ve dentro de `banco` y de sus hijos,
    // así que desde aquí solo se puede probar lo público.
    #[test]
    fn lo_publico_usa_lo_privado() {
        assert_eq!(banco::coste_transferencia(100), 102);
    }

    #[test]
    fn modulos_anidados() {
        assert_eq!(tienda::caja::cobrar(5), "cobrados 5 €");
        assert!(!tienda::almacen::hay_stock(0));
    }
}
