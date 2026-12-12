//! Lección 15 · match, patrones y let else
//! Rust Book: capítulos 6.2, 6.3 y 18
//!
//! Ejecutar: cargo run -p match-patrones
//! Tests:    cargo test -p match-patrones

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// `match` compara un valor con varios patrones y ejecuta el primero que encaja.
// Debe ser EXHAUSTIVO: `_` recoge "todo lo demás".
fn nombre_del_dia(n: u32) -> &'static str {
    match n {
        1 => "lunes",
        2 => "martes",
        3 => "miércoles",
        4 => "jueves",
        5 => "viernes",
        6 | 7 => "fin de semana", // `|`: varios valores en un brazo
        _ => "no existe",
    }
}

fn basico() {
    for n in [1, 6, 9] {
        println!("{n} → {}", nombre_del_dia(n));
    }
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Patrones con rangos, guardas (`if` dentro del brazo) y tuplas.
fn etapa(edad: u32) -> &'static str {
    match edad {
        0..=12 => "niñez",
        13..=17 => "adolescencia",
        e if e >= 65 => "tercera edad",
        _ => "adultez",
    }
}

fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

fn intermedio() {
    println!("edad 70 → {}", etapa(70));
    for n in 1..=15 {
        print!("{} ", fizzbuzz(n));
    }
    println!();
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Desarmar con patrones, y `let else`: si el patrón no encaja, el `else` DEBE salir.
fn cuadrante(punto: (i32, i32)) -> &'static str {
    match punto {
        (0, 0) => "origen",
        (_, 0) | (0, _) => "sobre un eje",
        (x, y) if x > 0 && y > 0 => "primer cuadrante",
        _ => "otro cuadrante",
    }
}

fn parsear_edad(texto: &str) -> Option<u32> {
    let Ok(edad) = texto.trim().parse::<u32>() else {
        return None;
    };
    if edad > 150 { None } else { Some(edad) }
}

fn avanzado() {
    println!("(3, 4) → {}", cuadrante((3, 4)));
    println!("(0, 5) → {}", cuadrante((0, 5)));
    let (x, y) = (10, 20); // `let` también usa un patrón
    println!("x = {x}, y = {y}");
    println!("parsear ' 42 ' → {:?}", parsear_edad(" 42 "));
    println!("parsear 'abc' → {:?}", parsear_edad("abc"));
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
    fn match_simple() {
        assert_eq!(nombre_del_dia(1), "lunes");
        assert_eq!(nombre_del_dia(7), "fin de semana");
        assert_eq!(nombre_del_dia(0), "no existe");
    }

    #[test]
    fn rangos_y_guardas() {
        assert_eq!(etapa(5), "niñez");
        assert_eq!(etapa(15), "adolescencia");
        assert_eq!(etapa(30), "adultez");
        assert_eq!(etapa(80), "tercera edad");
    }

    #[test]
    fn tuplas() {
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(7), "7");
        assert_eq!(cuadrante((0, 0)), "origen");
        assert_eq!(cuadrante((-1, 0)), "sobre un eje");
        assert_eq!(cuadrante((-1, -1)), "otro cuadrante");
    }

    #[test]
    fn let_else() {
        assert_eq!(parsear_edad("30"), Some(30));
        assert_eq!(parsear_edad("abc"), None);
        assert_eq!(parsear_edad("200"), None);
    }
}
