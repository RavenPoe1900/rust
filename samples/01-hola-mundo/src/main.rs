//! Lección 01 · Hola mundo: programa, comentarios, variables y tipos
//!
//! Ejecutar: cargo run -p hola-mundo
//! Tests:    cargo test -p hola-mundo

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Un programa ejecuta sus instrucciones en orden, de arriba abajo.
// Cada instrucción termina en `;`.
fn basico() {
    println!("¡Hola, mundo!");
    println!("Primero");
    println!("Segundo"); // un comentario al final de una línea
    // println!("Esta línea está comentada: Rust no la ejecuta");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Variables: un nombre para un valor. Se crean con `let` y se usan con {nombre}.
fn intermedio() {
    let nombre = "Ana";
    let edad = 30;
    println!("{nombre} tiene {edad} años");

    let precio = 20;
    let cantidad = 3;
    let total = precio * cantidad; // el resultado de una operación también se guarda
    println!("Total: {total}");
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Un valor de cada tipo básico, con el tipo escrito después de `:`.
// Normalmente no hace falta escribirlo: Rust lo deduce.
fn avanzado() {
    let entero: i32 = -5;
    let decimal: f64 = 3.14;
    let activo: bool = true;
    let texto: &str = "Ana";
    let construido: String = format!("Hola, {texto}");
    println!("entero = {entero}");
    println!("decimal = {decimal}");
    println!("activo = {activo}");
    println!("texto = {texto}");
    println!("construido = {construido}");
}

fn main() {
    println!("── básico ──");
    basico();
    println!("── intermedio ──");
    intermedio();
    println!("── avanzado ──");
    avanzado();
}

// Los tests se explican en la lección 08. Por ahora: comprueban que un cálculo da lo esperado.
#[cfg(test)]
mod tests {
    #[test]
    fn multiplicar_variables() {
        let precio = 20;
        let cantidad = 3;
        assert_eq!(precio * cantidad, 60);
    }

    #[test]
    fn format_construye_texto() {
        let texto = "Ana";
        assert_eq!(format!("Hola, {texto}"), "Hola, Ana");
    }
}
