//! Lección 14 · Bucles y rangos
//! Rust Book: capítulo 3.5
//!
//! Ejecutar: cargo run -p bucles-rangos
//! Tests:    cargo test -p bucles-rangos

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Tres bucles: `loop` (hasta `break`), `while` (mientras se cumpla) y `for` (recorrer).
fn suma_hasta(n: u32) -> u32 {
    let mut total = 0; // lo que debe durar entre vueltas se crea ANTES del bucle
    for i in 1..=n {
        total += i;
    }
    total
}

fn basico() {
    let mut n = 3;
    while n > 0 {
        print!("{n}... ");
        n -= 1;
    }
    println!("¡Despegue!");
    println!("suma de 1 a 100 = {}", suma_hasta(100));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// `loop` puede DEVOLVER un valor con `break valor`. Rangos: `a..b` y `a..=b`.
fn primer_multiplo(desde: u32, de: u32) -> u32 {
    let mut n = desde;
    loop {
        if n % de == 0 {
            break n;
        }
        n += 1;
    }
}

fn intermedio() {
    println!("primer múltiplo de 7 desde 30: {}", primer_multiplo(30, 7));
    for i in 1..4 {
        print!("{i} "); // 1..4  = 1, 2, 3 (sin el 4)
    }
    for i in (1..=3).rev() {
        print!("{i} "); // 1..=3 = 1, 2, 3 (con el 3), al revés
    }
    println!();
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // salta a la siguiente vuelta
        }
        print!("{i} ");
    }
    println!();
    for (indice, fruta) in ["manzana", "pera"].iter().enumerate() {
        println!("{indice}: {fruta}");
    }
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Bucles dentro de bucles: una etiqueta ('externo) permite salir de los dos a la vez.
fn primer_par_que_suma(objetivo: i32, numeros: &[i32]) -> Option<(i32, i32)> {
    let mut encontrado = None;
    'externo: for i in 0..numeros.len() {
        for j in (i + 1)..numeros.len() {
            if numeros[i] + numeros[j] == objetivo {
                encontrado = Some((numeros[i], numeros[j]));
                break 'externo;
            }
        }
    }
    encontrado
}

fn tabla_de_multiplicar(hasta: u32) {
    for fila in 1..=hasta {
        for col in 1..=hasta {
            print!("{:4}", fila * col);
        }
        println!();
    }
}

fn avanzado() {
    println!("par que suma 10 → {:?}", primer_par_que_suma(10, &[1, 4, 6, 9]));
    tabla_de_multiplicar(4);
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
    fn sumas_con_for() {
        assert_eq!(suma_hasta(0), 0);
        assert_eq!(suma_hasta(100), 5050);
    }

    #[test]
    fn loop_devuelve_valor() {
        assert_eq!(primer_multiplo(30, 7), 35);
        assert_eq!(primer_multiplo(14, 7), 14);
    }

    #[test]
    fn rangos() {
        let mut v = 0;
        for i in 1..4 {
            v += i;
        }
        assert_eq!(v, 6); // 1 + 2 + 3, sin el 4
    }

    #[test]
    fn etiquetas() {
        assert_eq!(primer_par_que_suma(10, &[1, 4, 6]), Some((4, 6)));
        assert_eq!(primer_par_que_suma(100, &[1, 2]), None);
    }
}
