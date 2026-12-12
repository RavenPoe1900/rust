//! Lección 02 · Funciones
//!
//! Ejecutar: cargo run -p funciones
//! Tests:    cargo test -p funciones

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Funciones sin resultado: solo hacen algo (imprimir).
fn saludar() {
    println!("¡Hola!");
}

// Un parámetro: una variable que se rellena con el valor que se pasa al llamar.
fn saludar_a(nombre: &str) {
    println!("¡Hola, {nombre}!");
}

fn basico() {
    saludar();
    saludar_a("Ana");
    saludar_a("Luis");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Funciones que devuelven un resultado: el tipo va después de `->`
// y se devuelve la última línea SIN `;`.
fn doble(n: i32) -> i32 {
    n * 2
}

fn sumar(a: i32, b: i32) -> i32 {
    a + b // con `;` esto no devolvería nada y el compilador daría error
}

fn area(ancho: i32, alto: i32) -> i32 {
    ancho * alto
}

fn saludo(nombre: &str) -> String {
    format!("Hola, {nombre}!") // `format!` construye el texto y lo devuelve
}

fn intermedio() {
    println!("doble(21) = {}", doble(21));
    println!("sumar(2, 3) = {}", sumar(2, 3));
    println!("area(3, 4) = {}", area(3, 4));
    println!("{}", saludo("Cargo"));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Funciones que usan otras funciones, y `return` para salir antes.
fn precio_con_iva(precio: f64) -> f64 {
    precio * 1.21
}

fn ticket(producto: &str, precio: f64) -> String {
    let total = precio_con_iva(precio); // llama a la otra función
    format!("{producto}: {total:.2} €")
}

fn absoluto(n: i32) -> i32 {
    if n < 0 {
        return -n; // sale aquí
    }
    n // si no salió antes, devuelve n
}

fn avanzado() {
    println!("{}", ticket("Teclado", 50.0));
    println!("absoluto(-7) = {}, absoluto(3) = {}", absoluto(-7), absoluto(3));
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
    fn devuelven_su_ultima_linea() {
        assert_eq!(doble(21), 42);
        assert_eq!(sumar(-1, 1), 0);
        assert_eq!(area(3, 4), 12);
    }

    #[test]
    fn construyen_texto() {
        assert_eq!(saludo("Rust"), "Hola, Rust!");
        assert_eq!(ticket("Teclado", 50.0), "Teclado: 60.50 €");
    }

    #[test]
    fn return_sale_antes() {
        assert_eq!(absoluto(-7), 7);
        assert_eq!(absoluto(3), 3);
        assert_eq!(absoluto(0), 0);
    }
}
