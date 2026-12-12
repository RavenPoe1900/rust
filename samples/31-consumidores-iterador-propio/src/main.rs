//! Lección 31 · Consumidores, más adaptadores e iterador propio
//! Rust Book: capítulos 13.2 y 13.3
//!
//! Ejecutar: cargo run -p consumidores-iteradores
//! Tests:    cargo test -p consumidores-iteradores

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Consumidores: recorren el iterador y dan un resultado.
fn basico() {
    let numeros = vec![1, 2, 3, 4, 5, 6];
    let pares: Vec<i32> = numeros.iter().filter(|n| *n % 2 == 0).copied().collect();
    println!("collect: {pares:?}");
    println!("sum: {}", numeros.iter().sum::<i32>());
    println!("count: {}", numeros.iter().filter(|n| **n > 3).count());
    println!("find: {:?}", numeros.iter().find(|n| **n > 3));
    println!("min: {:?}, max: {:?}", numeros.iter().min(), numeros.iter().max());
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Más adaptadores y consumidores útiles.
fn intermedio() {
    let nombres = ["ana", "luis", "eva"];
    let edades = [30, 25, 35];
    let pares: Vec<String> = nombres.iter().zip(edades).map(|(n, e)| format!("{n}:{e}")).collect();
    println!("zip: {pares:?}");
    println!("fold: {}", edades.iter().fold(0, |acc, e| acc + e)); // ≈ reduce
    let frases = ["hola mundo", "adiós mundo"];
    let palabras: Vec<&str> = frases.iter().flat_map(|f| f.split(' ')).collect();
    println!("flat_map: {palabras:?}");
    let datos = [1, 3, 6, 10];
    let diferencias: Vec<i32> = datos.windows(2).map(|w| w[1] - w[0]).collect();
    println!("windows: {diferencias:?}");
    let (p, i): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| n % 2 == 0);
    println!("partition: {p:?} {i:?}");
    println!(
        "any={} all={} position={:?} max_by_key={:?}",
        datos.iter().any(|&x| x > 5),
        datos.iter().all(|&x| x > 0),
        datos.iter().position(|&x| x == 6),
        nombres.iter().max_by_key(|n| n.len())
    );
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Un iterador propio: basta con implementar `next`. Este es infinito
// (hasta que el número no cabe en u64), así que se usa con `take` o `take_while`.
struct Fibonacci {
    actual: u64,
    siguiente: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Self { actual: 0, siguiente: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let r = self.actual;
        self.actual = self.siguiente;
        self.siguiente = r.checked_add(self.siguiente)?; // None al desbordar → fin
        Some(r)
    }
}

fn avanzado() {
    let primeros: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("fib: {primeros:?}");
    let suma_pares: u64 = Fibonacci::new().take_while(|&n| n < 100).filter(|n| n % 2 == 0).sum();
    println!("suma de fib pares < 100: {suma_pares}");
    println!("elementos antes de que el siguiente desborde u64: {}", Fibonacci::new().count());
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
    fn consumidores() {
        let v = [1, 2, 3];
        assert_eq!(v.iter().sum::<i32>(), 6);
        assert_eq!(v.iter().count(), 3);
        assert_eq!(v.iter().find(|n| **n == 2), Some(&2));
        assert_eq!(v.iter().find(|n| **n == 9), None);
    }

    #[test]
    fn adaptadores() {
        assert_eq!([1, 2, 3].iter().fold(0, |a, b| a + b), 6);
        let (p, i): (Vec<i32>, Vec<i32>) = (1..=4).partition(|n| n % 2 == 0);
        assert_eq!((p, i), (vec![2, 4], vec![1, 3]));
    }

    #[test]
    fn iterador_propio() {
        let v: Vec<u64> = Fibonacci::new().take(6).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5]);
        assert_eq!(Fibonacci::new().take_while(|&n| n < 10).count(), 7); // 0 1 1 2 3 5 8
    }
}
