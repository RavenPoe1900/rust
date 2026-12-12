//! Lección 13 · Condiciones e if
//! Rust Book: capítulo 3.5
//!
//! Ejecutar: cargo run -p condiciones-if
//! Tests:    cargo test -p condiciones-if

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Una condición es una pregunta cuya respuesta es `bool` (true/false).
// Se combinan con && ("y"), || ("o") y ! ("no").
fn puede_entrar(edad: u32, tiene_entrada: bool) -> bool {
    edad >= 18 && tiene_entrada
}

fn es_fin_de_semana(dia: &str) -> bool {
    dia == "sábado" || dia == "domingo"
}

fn basico() {
    println!("5 > 3: {}, 5 == 3: {}, 5 != 3: {}", 5 > 3, 5 == 3, 5 != 3);
    println!("puede_entrar(20, true) = {}", puede_entrar(20, true));
    println!("puede_entrar(15, true) = {}", puede_entrar(15, true));
    println!("¿domingo es fin de semana? {}", es_fin_de_semana("domingo"));
    println!("!true = {}", !true);
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// `if` / `else if` / `else` elige qué código ejecutar.
// La condición DEBE ser bool: `if 1 { }` no compila.
fn clasificar(n: i32) -> &'static str {
    if n < 0 {
        "negativo"
    } else if n == 0 {
        "cero"
    } else {
        "positivo"
    }
}

fn intermedio() {
    let temperatura = 30;
    if temperatura > 25 {
        println!("Hace calor");
    } else {
        println!("No hace calor");
    }
    println!("-3 es {}, 0 es {}, 7 es {}", clasificar(-3), clasificar(0), clasificar(7));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// `if` también PRODUCE un valor: todas las ramas, del mismo tipo y con `else`.
// Lo que se crea dentro de las llaves de un `if` no existe fuera.
fn precio_entrada(edad: u32) -> u32 {
    if edad < 12 {
        5
    } else if edad >= 65 {
        7
    } else {
        10
    }
}

fn avanzado() {
    let edad = 20;
    let tipo = if edad >= 18 { "adulto" } else { "menor" };
    println!("tipo = {tipo}");
    for edad in [8, 30, 70] {
        println!("entrada para {edad} años: {} €", precio_entrada(edad));
    }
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
    fn condiciones_combinadas() {
        assert!(puede_entrar(18, true));
        assert!(!puede_entrar(18, false));
        assert!(!puede_entrar(17, true));
        assert!(es_fin_de_semana("sábado"));
        assert!(!es_fin_de_semana("lunes"));
    }

    #[test]
    fn clasifica() {
        assert_eq!(clasificar(-1), "negativo");
        assert_eq!(clasificar(0), "cero");
        assert_eq!(clasificar(5), "positivo");
    }

    #[test]
    fn if_produce_valor() {
        assert_eq!(precio_entrada(5), 5);
        assert_eq!(precio_entrada(12), 10); // límite: 12 ya no es "menor de 12"
        assert_eq!(precio_entrada(65), 7);
    }
}
