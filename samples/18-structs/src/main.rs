//! Lección 18 · Structs y métodos
//! Rust Book: capítulo 5
//!
//! Un struct agrupa datos relacionados (como una clase sin herencia).
//! El comportamiento se añade con bloques `impl`.

use std::fmt;
use std::ops::Add;

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// `#[derive(...)]` genera implementaciones automáticas:
//   Debug → imprimir con {:?}; Clone → .clone(); PartialEq → comparar con ==
#[derive(Debug, Clone, PartialEq)]
struct Usuario {
    nombre: String,
    email: String,
    activo: bool,
    accesos: u64,
}

fn crear_usuario(nombre: String, email: String) -> Usuario {
    // "field init shorthand": `nombre` equivale a `nombre: nombre`
    Usuario { nombre, email, activo: true, accesos: 0 }
}

fn basico() {
    let mut u1 = crear_usuario("ana".into(), "ana@mail.com".into());
    u1.accesos += 1; // para modificar un campo, TODA la instancia debe ser `mut`
    println!("{} <{}> accesos={}", u1.nombre, u1.email, u1.accesos);

    // "struct update syntax": copia el resto de campos desde otra instancia
    let u2 = Usuario { email: "otra@mail.com".into(), ..u1.clone() };
    println!("{u2:?}");
    println!("{u1:#?}"); // Debug multilínea
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    // Función asociada (sin `self`): se llama con `Rectangulo::new(...)`.
    // Es la convención para "constructores".
    fn new(ancho: u32, alto: u32) -> Self {
        Self { ancho, alto }
    }

    fn cuadrado(lado: u32) -> Self {
        Self::new(lado, lado)
    }

    // Método: `&self` = presta la instancia (solo lectura).
    fn area(&self) -> u32 {
        self.ancho * self.alto
    }

    fn puede_contener(&self, otro: &Rectangulo) -> bool {
        self.ancho > otro.ancho && self.alto > otro.alto
    }

    // `&mut self` = presta con permiso de modificar.
    fn escalar(&mut self, factor: u32) {
        self.ancho *= factor;
        self.alto *= factor;
    }
}

fn intermedio() {
    let mut r = Rectangulo::new(10, 5);
    let c = Rectangulo::cuadrado(3);
    println!("área = {}, ¿contiene al cuadrado? {}", r.area(), r.puede_contener(&c));
    r.escalar(2);
    println!("escalado: {r:?}");
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Tuple structs, newtype pattern, unit structs y traits de la librería estándar.

// Newtype: envuelve un tipo para darle significado. El compilador NO deja
// mezclar Metros con Segundos aunque ambos sean f64.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Metros(f64);

impl Add for Metros {
    type Output = Metros;
    fn add(self, otro: Metros) -> Metros {
        Metros(self.0 + otro.0)
    }
}

// Unit struct: sin campos. Útil como marcador o para implementar traits.
struct Reloj;
impl Reloj {
    fn nombre(&self) -> &'static str {
        "reloj del sistema"
    }
}

// `Display` define cómo se ve con `{}` (para usuarios); `Debug` es para programadores.
impl fmt::Display for Rectangulo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}×{}", self.ancho, self.alto)
    }
}

fn avanzado() {
    let total = Metros(1.5) + Metros(2.0); // gracias a `impl Add`
    println!("total = {total:?}");
    println!("¿1.5m < 2m? {}", Metros(1.5) < Metros(2.0)); // PartialOrd
    println!("{}", Reloj.nombre());
    let r = Rectangulo::new(4, 3);
    println!("Display: {r}  |  Debug: {r:?}");
    let texto = r.to_string(); // Display da `.to_string()` gratis
    println!("to_string = {texto}");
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
    fn usuario_nuevo() {
        let u = crear_usuario("a".into(), "a@a".into());
        assert!(u.activo);
        assert_eq!(u.accesos, 0);
        let copia = Usuario { nombre: "b".into(), ..u.clone() };
        assert_ne!(u, copia);
        assert_eq!(copia.email, "a@a");
    }

    #[test]
    fn rectangulo() {
        let mut r = Rectangulo::new(4, 3);
        assert_eq!(r.area(), 12);
        assert!(r.puede_contener(&Rectangulo::cuadrado(2)));
        assert!(!r.puede_contener(&Rectangulo::cuadrado(3)));
        r.escalar(2);
        assert_eq!(r, Rectangulo::new(8, 6));
        assert_eq!(r.to_string(), "8×6");
    }

    #[test]
    fn newtype() {
        assert_eq!(Metros(1.0) + Metros(2.0), Metros(3.0));
        assert!(Metros(1.0) < Metros(1.5));
    }
}
