//! Lección 24 · Módulos en archivos, campos privados y dependencias
//! Rust Book: capítulos 7.5 y 14
//!
//! Ejecutar: cargo run -p modulos-archivos
//! Tests:    cargo test -p modulos-archivos

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// `mod inventario;` (con `;` y sin llaves) carga el módulo desde src/inventario.rs.
// Sin esta línea, el archivo inventario.rs no se compilaría.
mod inventario;

// `pub use`: re-exporta `Producto` como si estuviera en la raíz del crate.
pub use inventario::Producto;

fn basico() {
    let p = Producto::new("teclado", 3).expect("nombre válido");
    println!("{} → stock {}", p.nombre(), p.stock());
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Campos privados: solo se crea con `Producto::new`, que comprueba las reglas,
// y solo se cambia con métodos. Así un Producto siempre es válido.
fn intermedio() {
    println!("nombre vacío → {:?}", Producto::new("", 1));
    let mut p = Producto::new("mouse", 1).unwrap();
    // p.stock = 100; // ❌ error[E0616]: field `stock` of struct `Producto` is private
    println!("vender 1 → {:?}", p.vender(1));
    println!("vender 1 más → {:?}", p.vender(1));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Un submódulo privado (`auditoria`) cuya función es `pub(super)`: solo `inventario`
// puede llamarla. Desde aquí, ni se ve.
fn avanzado() {
    let mut p = Producto::new("teclado", 3).unwrap();
    println!("{:?}", p.vender(2)); // imprime la línea de auditoría
    println!("stock final: {}", p.stock());
    // inventario::auditoria::registrar("x", 1); // ❌ error[E0603]: module `auditoria` is private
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
    fn constructor_comprueba_las_reglas() {
        assert!(Producto::new("", 1).is_none());
        assert!(Producto::new("x", 0).is_some());
    }

    #[test]
    fn solo_se_cambia_con_metodos() {
        let mut p = Producto::new("mouse", 1).unwrap();
        assert!(p.vender(1).is_ok());
        assert!(p.vender(1).is_err());
        assert_eq!(p.stock(), 0);
    }
}
