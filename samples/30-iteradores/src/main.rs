//! Lección 30 · Iteradores: qué son, map, filter y pereza
//! Rust Book: capítulo 13.2
//!
//! Ejecutar: cargo run -p iteradores
//! Tests:    cargo test -p iteradores

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Un iterador entrega elementos de uno en uno con `next()`: Some(x) o None al acabar.
// `for` hace exactamente eso por dentro.
fn basico() {
    let frutas = vec!["manzana", "pera", "uva"];
    let mut it = frutas.iter();
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next()); // ya no quedan
    for f in frutas.iter() {
        print!("{f} ");
    }
    println!();
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// iter() presta, iter_mut() presta para cambiar, into_iter() entrega (consume la lista).
fn intermedio() {
    let mut v = vec![1, 2, 3];
    for x in v.iter() {
        print!("{x} "); // x es &i32: solo se lee
    }
    println!();
    for x in v.iter_mut() {
        *x += 10; // x es &mut i32: se cambia el original
    }
    println!("después de iter_mut: {v:?}");
    let textos: Vec<String> = v.into_iter().map(|n| n.to_string()).collect();
    println!("into_iter + map: {textos:?}"); // `v` ya no se puede usar
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Adaptadores (`map`, `filter`) encadenados, y la pereza: nada se calcula sin consumidor.
fn pares_al_cuadrado(numeros: &[i32]) -> Vec<i32> {
    numeros.iter().filter(|n| *n % 2 == 0).map(|n| n * n).collect()
}

fn avanzado() {
    println!("{:?}", pares_al_cuadrado(&[1, 2, 3, 4, 5, 6]));

    let numeros = [1, 2, 3];
    let _sin_consumir = numeros.iter().map(|n| {
        println!("  (esto no se imprime: nadie consume el map)");
        n * 2
    });
    println!("sin consumidor no pasa nada");

    let dobles: Vec<i32> = numeros
        .iter()
        .map(|n| {
            println!("  procesando {n}");
            n * 2
        })
        .collect();
    println!("con collect: {dobles:?}");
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
    fn next_a_mano() {
        let v = [10, 20];
        let mut it = v.iter();
        assert_eq!(it.next(), Some(&10));
        assert_eq!(it.next(), Some(&20));
        assert_eq!(it.next(), None);
    }

    #[test]
    fn iter_mut_cambia_el_original() {
        let mut v = vec![1, 2];
        for x in v.iter_mut() {
            *x *= 3;
        }
        assert_eq!(v, vec![3, 6]);
    }

    #[test]
    fn map_y_filter() {
        assert_eq!(pares_al_cuadrado(&[1, 2, 3, 4]), vec![4, 16]);
        assert!(pares_al_cuadrado(&[1, 3]).is_empty());
    }
}
