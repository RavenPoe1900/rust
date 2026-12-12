//! Lección 27 · dyn, derive y traits estándar
//! Rust Book: capítulos 17.2 (trait objects) y apéndice C (derive)
//!
//! Ejecutar: cargo run -p dyn-derive
//! Tests:    cargo test -p dyn-derive

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// `Box<dyn Trait>`: tipos DISTINTOS en una misma lista.
// El método que toca se elige al ejecutar (despacho dinámico).
trait Figura {
    fn area(&self) -> f64;
    fn nombre(&self) -> &'static str;
}

struct Circulo(f64);
struct Cuadrado(f64);

impl Figura for Circulo {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn nombre(&self) -> &'static str {
        "círculo"
    }
}

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn nombre(&self) -> &'static str {
        "cuadrado"
    }
}

fn area_total(figuras: &[Box<dyn Figura>]) -> f64 {
    let mut total = 0.0;
    for f in figuras {
        total += f.area();
    }
    total
}

fn basico() {
    let figuras: Vec<Box<dyn Figura>> = vec![Box::new(Circulo(1.0)), Box::new(Cuadrado(2.0))];
    for f in &figuras {
        println!("{} → {:.2}", f.nombre(), f.area());
    }
    println!("área total: {:.2}", area_total(&figuras));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// `#[derive(...)]` escribe por ti la implementación de traits estándar.
#[derive(Debug, Clone, PartialEq, Default)]
struct Usuario {
    nombre: String,
    edad: u32,
}

fn intermedio() {
    let a = Usuario { nombre: "Ana".into(), edad: 30 };
    let b = a.clone(); // Clone
    println!("{:?}", a); // Debug
    println!("¿iguales? {}", a == b); // PartialEq
    println!("por defecto: {:?}", Usuario::default()); // Default
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// `Default` con `..`, y `From`/`Into` para convertir entre tipos.
#[derive(Debug, Default, PartialEq)]
struct Config {
    puerto: u16,
    debug: bool,
}

impl From<u16> for Config {
    fn from(puerto: u16) -> Self {
        Config { puerto, ..Default::default() } // el resto de campos, por defecto
    }
}

fn avanzado() {
    let c1 = Config::from(8080);
    let c2: Config = 3000.into(); // `Into` viene gratis al implementar `From`
    println!("{c1:?}");
    println!("{c2:?}");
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
    fn dyn_mezcla_tipos() {
        let figuras: Vec<Box<dyn Figura>> = vec![Box::new(Cuadrado(1.0)), Box::new(Cuadrado(2.0))];
        assert_eq!(area_total(&figuras), 5.0);
        assert_eq!(figuras[0].nombre(), "cuadrado");
    }

    #[test]
    fn derive() {
        let u = Usuario { nombre: "x".into(), edad: 1 };
        assert_eq!(u.clone(), u);
        assert_eq!(Usuario::default(), Usuario { nombre: String::new(), edad: 0 });
    }

    #[test]
    fn from_e_into() {
        assert_eq!(Config::from(80), Config { puerto: 80, debug: false });
        let c: Config = 443.into();
        assert_eq!(c.puerto, 443);
    }
}
