//! Lección 04 · Recursividad: funciones que se llaman a sí mismas
//!
//! Ejecutar: cargo run -p recursividad
//! Tests:    cargo test -p recursividad

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Caso base (cuándo parar) + paso recursivo (llamarse con algo más pequeño).
fn cuenta_atras(n: i32) {
    if n <= 0 {
        println!("¡Despegue!");
        return;
    }
    println!("{n}...");
    cuenta_atras(n - 1);
}

fn factorial(n: u64) -> u64 {
    if n == 0 {
        return 1; // caso base
    }
    n * factorial(n - 1) // paso recursivo
}

fn basico() {
    cuenta_atras(3);
    println!("factorial(5) = {}", factorial(5));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Más problemas que se reducen a uno más pequeño del mismo tipo.
fn suma_digitos(n: u32) -> u32 {
    if n < 10 {
        return n;
    }
    n % 10 + suma_digitos(n / 10) // última cifra + suma del resto
}

fn fibonacci(n: u32) -> u32 {
    if n < 2 {
        return n; // dos casos base: 0 y 1
    }
    fibonacci(n - 1) + fibonacci(n - 2)
}

fn intermedio() {
    println!("suma_digitos(1234) = {}", suma_digitos(1234));
    println!("fibonacci(10) = {}", fibonacci(10));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Cada llamada tiene sus PROPIAS variables. La traza lo muestra:
// la sangría crece con cada llamada y cada nivel conserva su `n`.
fn factorial_con_traza(n: u64, nivel: usize) -> u64 {
    let sangria = "    ".repeat(nivel);
    println!("{sangria}entra factorial({n})");
    if n == 0 {
        println!("{sangria}caso base: devuelve 1");
        return 1;
    }
    let resto = factorial_con_traza(n - 1, nivel + 1);
    let resultado = n * resto;
    println!("{sangria}sale factorial({n}): {n} * {resto} = {resultado}");
    resultado
}

// La misma suma, con recursividad y con un bucle (lección 14).
// El bucle no usa la pila de llamadas: no se desborda con números grandes.
fn suma_hasta_recursiva(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    n + suma_hasta_recursiva(n - 1)
}

fn suma_hasta_bucle(n: u64) -> u64 {
    let mut total = 0;
    let mut i = n;
    while i > 0 {
        total += i;
        i -= 1;
    }
    total
}

fn avanzado() {
    let r = factorial_con_traza(3, 0);
    println!("resultado final: {r}");
    println!("suma hasta 100: recursiva = {}, bucle = {}", suma_hasta_recursiva(100), suma_hasta_bucle(100));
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
    fn factorial_casos() {
        assert_eq!(factorial(0), 1); // caso base
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(20), 2_432_902_008_176_640_000); // el mayor que cabe en u64
    }

    #[test]
    fn suma_de_cifras_y_fibonacci() {
        assert_eq!(suma_digitos(1234), 10);
        assert_eq!(suma_digitos(7), 7);
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(10), 55);
    }

    #[test]
    fn la_traza_da_el_mismo_resultado() {
        assert_eq!(factorial_con_traza(3, 0), factorial(3));
    }

    #[test]
    fn recursividad_y_bucle_coinciden() {
        for n in [0, 1, 10, 100] {
            assert_eq!(suma_hasta_recursiva(n), suma_hasta_bucle(n));
        }
        assert_eq!(suma_hasta_bucle(1_000_000), 500_000_500_000); // el bucle no se desborda
    }
}
