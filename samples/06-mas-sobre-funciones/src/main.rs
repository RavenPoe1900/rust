//! Lección 06 · Más detalles sobre funciones
//!
//! Ejecutar: cargo run -p mas-sobre-funciones
//! Tests:    cargo test -p mas-sobre-funciones

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// `main` está más abajo y llama a `basico`, que está aquí arriba:
// el orden en que se escriben las funciones no importa.
fn basico() {
    saludar(); // `saludar` está escrita más abajo
}

fn saludar() {
    println!("Puedo usarse antes de estar escrita");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
/// Devuelve el área de un círculo de radio `r`.
///
/// Este comentario con `///` es documentación: aparece al pasar el ratón
/// por encima de `area_circulo` y en `cargo doc --open`.
fn area_circulo(r: f64) -> f64 {
    // Una función dentro de otra: solo se puede usar aquí dentro.
    // No ve las variables de `area_circulo`: lo que necesite, por parámetro.
    fn al_cuadrado(x: f64) -> f64 {
        x * x
    }
    3.14159 * al_cuadrado(r)
}

// Sin parámetros opcionales: dos funciones, y la corta llama a la larga.
fn saludar_con(nombre: &str, saludo: &str) -> String {
    format!("{saludo}, {nombre}")
}

fn saludar_a(nombre: &str) -> String {
    saludar_con(nombre, "Hola")
}

fn intermedio() {
    println!("area_circulo(2.0) = {:.2}", area_circulo(2.0));
    println!("{}", saludar_a("Ana"));
    println!("{}", saludar_con("Luis", "Buenos días"));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// `-> !`: una función que NUNCA vuelve, porque detiene el programa.
fn fallar(mensaje: &str) -> ! {
    panic!("{mensaje}");
}

fn dividir(a: i32, b: i32) -> i32 {
    if b == 0 {
        fallar("no se puede dividir entre cero");
    }
    a / b
}

// `todo!()` deja una función sin terminar pero compilando. Si se llama, se detiene
// con "not yet implemented". Aquí no se llama: solo está para que veas cómo se escribe.
#[allow(dead_code)]
fn calcular_envio(_peso: f64) -> f64 {
    todo!()
}

fn avanzado() {
    println!("dividir(10, 2) = {}", dividir(10, 2));
    // dividir(1, 0) detendría el programa: lo comprueba un test.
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
    fn funcion_interior_y_documentada() {
        assert!((area_circulo(1.0) - 3.14159).abs() < 1e-9);
    }

    #[test]
    fn sin_parametros_por_defecto() {
        assert_eq!(saludar_a("Ana"), "Hola, Ana");
        assert_eq!(saludar_con("Ana", "Hey"), "Hey, Ana");
    }

    #[test]
    fn dividir_normal() {
        assert_eq!(dividir(10, 2), 5);
    }

    // `should_panic`: el test pasa si la función detiene el programa (lección 32).
    #[test]
    #[should_panic(expected = "no se puede dividir entre cero")]
    fn dividir_entre_cero_se_detiene() {
        dividir(1, 0);
    }
}
