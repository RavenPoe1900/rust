//! Lección 12 · Shadowing, overflow y conversiones
//! Rust Book: capítulos 3.1 (shadowing) y 3.2 (overflow)
//!
//! Ejecutar: cargo run -p shadowing-overflow-conversiones
//! Tests:    cargo test -p shadowing-overflow-conversiones

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Shadowing: un nuevo `let` con el mismo nombre crea OTRA variable,
// que puede tener otro tipo. Con `mut` eso no se puede.
fn basico() {
    let espacios = "   ";
    let espacios = espacios.len(); // ahora es un número (usize)
    println!("espacios = {espacios}");

    let entrada = "42";
    let entrada: i32 = entrada.parse().expect("no es un número"); // texto → número
    println!("entrada + 1 = {}", entrada + 1);
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Overflow: en debug, `255u8 + 1` detiene el programa; en release da la vuelta.
// Para decidir tú qué pasa, se usan estos métodos:
fn intermedio() {
    let n: u8 = 255;
    println!("wrapping:    {}", n.wrapping_add(1)); // 0       (da la vuelta)
    println!("checked:     {:?}", n.checked_add(1)); // None    (avisa)
    println!("saturating:  {}", n.saturating_add(1)); // 255    (se queda en el máximo)
    println!("overflowing: {:?}", n.overflowing_add(1)); // (0, true)
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Conversiones: `as` puede perder datos en silencio; `try_from` falla de forma segura;
// `from` solo existe cuando la conversión nunca falla.
fn avanzado() {
    let grande: i32 = 300;
    println!("as u8:    {}", grande as u8); // 44 (300 - 256) ⚠️
    println!("try_from: {:?}", u8::try_from(grande)); // Err(...)
    println!("from:     {}", i64::from(grande)); // siempre seguro
    println!("3.9 as i32 = {}", 3.9_f64 as i32); // corta los decimales: 3

    let bien = "42".parse::<i32>(); // turbofish `::<T>` para decir el tipo
    let mal = "hola".parse::<i32>();
    println!("{bien:?} {mal:?}");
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
    #[test]
    fn shadowing_cambia_tipo() {
        let v = "123";
        let v: u32 = v.parse().unwrap();
        assert_eq!(v + 1, 124);
    }

    #[test]
    fn overflow_explicito() {
        let n: u8 = 255;
        assert_eq!(n.wrapping_add(1), 0);
        assert_eq!(n.checked_add(1), None);
        assert_eq!(n.saturating_add(1), 255);
        assert_eq!(n.overflowing_add(1), (0, true));
    }

    #[test]
    fn conversiones() {
        assert_eq!(300_i32 as u8, 44);
        assert!(u8::try_from(300_i32).is_err());
        assert_eq!(u8::try_from(200_i32), Ok(200));
        assert_eq!(i64::from(300_i32), 300);
        assert!("abc".parse::<i32>().is_err());
    }
}
