//! Lección 07 · Macros y formato de texto
//!
//! Ejecutar: cargo run -p macros-y-formato
//! Tests:    cargo test -p macros-y-formato

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Las macros terminan en `!` y aceptan un número variable de valores.
fn basico() {
    let nombre = "Rust";
    println!("Hola, {nombre}!"); // la variable dentro de { }
    println!("Hola, {}!", nombre); // o el valor después del texto
    println!("{} + {} = {}", 2, 3, 2 + 3); // tantos valores como { }
    print!("sin ");
    print!("salto");
    println!();
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// `format!` devuelve el texto en vez de imprimirlo; `vec!` crea una lista;
// `eprintln!` escribe en la salida de errores; `dbg!` muestra un valor para depurar.
fn etiqueta(producto: &str, precio: f64) -> String {
    format!("{producto}: {precio:.2} €")
}

fn intermedio() {
    let texto = etiqueta("Teclado", 49.9);
    println!("{texto}");
    let numeros = vec![10, 20, 30];
    println!("{:?}", numeros);
    eprintln!("(esto va a la salida de errores)");
    let doble = dbg!(21 * 2); // imprime [src/main.rs:..] 21 * 2 = 42 y deja pasar el valor
    println!("doble = {doble}");
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Opciones de formato dentro de las llaves, después de `:`.
fn avanzado() {
    let pi = 3.14159;
    println!("[{pi:.2}]"); // 2 decimales           → [3.14]
    println!("[{:>8}]", "der"); // alinear a la derecha → [     der]
    println!("[{:<8}]", "izq"); // a la izquierda      → [izq     ]
    println!("[{:^8}]", "centro"); // centrado         → [ centro ]
    println!("[{:03}]", 7); // relleno con ceros        → [007]
    println!("{:?}", "Ana"); // Debug: con comillas    → "Ana"
    println!("{:#?}", (1, "dos")); // Debug en varias líneas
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
    fn format_devuelve_texto() {
        assert_eq!(etiqueta("Teclado", 49.9), "Teclado: 49.90 €");
    }

    #[test]
    fn opciones_de_formato() {
        assert_eq!(format!("{:.2}", 1.23456), "1.23");
        assert_eq!(format!("{:>5}", "a"), "    a");
        assert_eq!(format!("{:<5}|", "a"), "a    |");
        assert_eq!(format!("{:^5}", "a"), "  a  ");
        assert_eq!(format!("{:03}", 7), "007");
        assert_eq!(format!("{:?}", "Ana"), "\"Ana\"");
    }

    #[test]
    fn vec_crea_listas() {
        let v = vec![1, 2, 3];
        assert_eq!(v.len(), 3);
        assert_eq!(format!("{:?}", v), "[1, 2, 3]");
    }
}
