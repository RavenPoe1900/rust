//! Lección 11 · Tuplas y arrays
//! Rust Book: capítulo 3.2 (tipos compuestos)
//!
//! Ejecutar: cargo run -p tuplas-arrays
//! Tests:    cargo test -p tuplas-arrays

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Tupla: varios valores, de tipos distintos, en un orden fijo.
fn basico() {
    let persona: (&str, u8, bool) = ("Ana", 28, true);
    println!("nombre: {}, edad: {}, activa: {}", persona.0, persona.1, persona.2);
    let (nombre, edad, _) = persona; // desarmar; `_` ignora un valor
    println!("{nombre} tiene {edad} años");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Array: varios valores del MISMO tipo, con tamaño fijo.
fn intermedio() {
    let dias = ["lun", "mar", "mié", "jue", "vie"];
    println!("{:?}", dias);
    println!("primero: {}, último: {}, total: {}", dias[0], dias[4], dias.len());
    let ceros = [0; 3]; // [valor; cantidad]
    println!("{ceros:?}");
    let mut notas = [7, 9, 6];
    notas[2] = 8; // un array `mut` permite cambiar sus elementos
    println!("{notas:?}");
    // dias[10]; // ❌ al ejecutar: panic "index out of bounds"
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Funciones que reciben y devuelven tuplas y arrays.
fn minimo_y_maximo(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}

fn suma(numeros: [i32; 3]) -> i32 {
    numeros[0] + numeros[1] + numeros[2]
}

fn avanzado() {
    let (min, max) = minimo_y_maximo(8, 3); // devolver dos valores a la vez
    println!("min = {min}, max = {max}");
    println!("suma de [7, 9, 6] = {}", suma([7, 9, 6]));
    let matriz = [[1, 2], [3, 4]]; // un array de arrays
    println!("matriz[1][0] = {}", matriz[1][0]);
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
    fn tuplas() {
        let t = (1, 'a', true);
        assert_eq!(t.1, 'a');
        assert_eq!(minimo_y_maximo(8, 3), (3, 8));
        assert_eq!(minimo_y_maximo(1, 2), (1, 2));
    }

    #[test]
    fn arrays() {
        let a = [7; 4];
        assert_eq!(a, [7, 7, 7, 7]);
        assert_eq!(a.len(), 4);
        assert_eq!(suma([7, 9, 6]), 22);
    }
}
