//! Lección 05 · Funciones como valores
//!
//! Ejecutar: cargo run -p funciones-como-valores
//! Tests:    cargo test -p funciones-como-valores

fn doble(n: i32) -> i32 {
    n * 2
}
fn triple(n: i32) -> i32 {
    n * 3
}
fn cuadrado(n: i32) -> i32 {
    n * n
}
fn sumar_uno(n: i32) -> i32 {
    n + 1
}

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// `doble` es la función; `doble(4)` es su resultado.
// Sin paréntesis, la función se puede guardar en una variable.
fn basico() {
    let f = doble;
    println!("f(4) = {}", f(4));
    println!("doble(4) = {}", doble(4));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Pasar una función a otra. El tipo `fn(i32) -> i32` significa
// "una función que recibe un i32 y devuelve un i32".
fn aplicar(operacion: fn(i32) -> i32, valor: i32) -> i32 {
    operacion(valor)
}

fn dos_veces(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn intermedio() {
    println!("aplicar(doble, 5) = {}", aplicar(doble, 5));
    println!("aplicar(cuadrado, 5) = {}", aplicar(cuadrado, 5));
    println!("dos_veces(sumar_uno, 10) = {}", dos_veces(sumar_uno, 10));
    println!("dos_veces(doble, 10) = {}", dos_veces(doble, 10));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Devolver una función y guardar varias en una lista.
fn sumar(a: i32, b: i32) -> i32 {
    a + b
}
fn restar(a: i32, b: i32) -> i32 {
    a - b
}

fn elegir(signo: char) -> fn(i32, i32) -> i32 {
    if signo == '+' { sumar } else { restar }
}

fn avanzado() {
    let op = elegir('+');
    println!("elegir('+')(10, 3) = {}", op(10, 3));
    let op = elegir('-');
    println!("elegir('-')(10, 3) = {}", op(10, 3));

    let operaciones: [fn(i32) -> i32; 3] = [doble, triple, cuadrado];
    for op in operaciones {
        println!("op(4) = {}", op(4));
    }

    // Una función sin nombre (closure, lección 29) también vale si no usa variables de fuera.
    println!("aplicar(|n| n + 100, 5) = {}", aplicar(|n| n + 100, 5));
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
    fn una_variable_puede_guardar_una_funcion() {
        let f: fn(i32) -> i32 = triple;
        assert_eq!(f(4), 12);
    }

    #[test]
    fn pasar_funciones() {
        assert_eq!(aplicar(doble, 5), 10);
        assert_eq!(aplicar(cuadrado, 5), 25);
        assert_eq!(dos_veces(sumar_uno, 10), 12);
    }

    #[test]
    fn devolver_funciones() {
        assert_eq!(elegir('+')(10, 3), 13);
        assert_eq!(elegir('-')(10, 3), 7);
    }
}
