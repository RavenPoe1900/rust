//! Lección 25 · Traits
//! Rust Book: capítulo 10.2
//!
//! Ejecutar: cargo run -p traits
//! Tests:    cargo test -p traits
//!
//! Trait = un contrato de métodos (≈ interface de TS), que además se puede
//! implementar para tipos que no son tuyos, incluso i32 o String.

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Definir un trait con un método obligatorio y otro por defecto.
trait Resumen {
    fn resumir(&self) -> String; // obligatorio: cada tipo lo escribe

    fn vista_previa(&self) -> String {
        // por defecto: sirve para todos, pero se puede sobrescribir
        format!("(Leer más: {}...)", self.resumir())
    }
}

struct Noticia {
    titulo: String,
    autor: String,
}

struct Tweet {
    usuario: String,
    texto: String,
}

impl Resumen for Noticia {
    fn resumir(&self) -> String {
        format!("{}, por {}", self.titulo, self.autor)
    }
}

impl Resumen for Tweet {
    fn resumir(&self) -> String {
        format!("@{}: {}", self.usuario, self.texto)
    }
    fn vista_previa(&self) -> String {
        format!("🐦 {}", self.resumir()) // sobrescribe el método por defecto
    }
}

fn basico() {
    let n = Noticia { titulo: "Rust 2024".into(), autor: "Ana".into() };
    let t = Tweet { usuario: "rustlang".into(), texto: "nueva versión".into() };
    println!("{}", n.vista_previa());
    println!("{}", t.vista_previa());
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Un trait propio implementado para un tipo que no es tuyo (u32).
trait Paridad {
    fn es_par(&self) -> bool;
    fn describir_paridad(&self) -> &'static str {
        if self.es_par() { "par" } else { "impar" }
    }
}

impl Paridad for u32 {
    fn es_par(&self) -> bool {
        self % 2 == 0
    }
}

fn intermedio() {
    println!("4 es {}, 7 es {}", 4u32.describir_paridad(), 7u32.describir_paridad());
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// `&impl Trait`: "cualquier tipo que cumpla el trait".
fn notificar(item: &impl Resumen) -> String {
    format!("¡Atención! {}", item.resumir())
}

// `-> impl Trait`: "devuelvo algo que cumple el trait, sin decir qué tipo exacto".
fn ultima_noticia() -> impl Resumen {
    Noticia { titulo: "Sale Rust 1.90".into(), autor: "equipo de Rust".into() }
}

fn avanzado() {
    let t = Tweet { usuario: "x".into(), texto: "y".into() };
    println!("{}", notificar(&t));
    println!("{}", notificar(&ultima_noticia()));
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
    fn metodo_por_defecto_y_sobrescrito() {
        let n = Noticia { titulo: "T".into(), autor: "A".into() };
        assert_eq!(n.vista_previa(), "(Leer más: T, por A...)");
        let t = Tweet { usuario: "u".into(), texto: "x".into() };
        assert_eq!(t.vista_previa(), "🐦 @u: x");
    }

    #[test]
    fn trait_para_tipo_ajeno() {
        assert!(10u32.es_par());
        assert_eq!(3u32.describir_paridad(), "impar");
    }

    #[test]
    fn impl_trait() {
        let t = Tweet { usuario: "a".into(), texto: "b".into() };
        assert_eq!(notificar(&t), "¡Atención! @a: b");
        assert!(ultima_noticia().resumir().contains("Rust"));
    }
}
