//! Lección 03 · Ámbito (scope): dónde existe cada variable
//!
//! Ejecutar: cargo run -p ambito
//! Tests:    cargo test -p ambito

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Una variable existe desde su `let` hasta la `}` de su bloque.
// Desde dentro de un bloque se ven las variables de fuera; al revés, no.
fn basico() {
    let fuera = 1;
    {
        let dentro = 2;
        println!("dentro del bloque: fuera={fuera}, dentro={dentro}");
    } // ← `dentro` desaparece aquí
    println!("fuera del bloque: fuera={fuera}");
    // println!("{dentro}"); // ❌ error[E0425]: cannot find value `dentro` in this scope
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Cada función es su propio mundo: solo ve sus parámetros y sus variables.
// Un parámetro es una variable NUEVA: cambiarla no cambia el original.
fn duplicar_e_imprimir(mut n: i32) {
    n = n * 2; // cambia la copia de esta función
    println!("dentro de duplicar_e_imprimir: n = {n}");
}

// Para que el cambio llegue fuera, se DEVUELVE el valor nuevo.
fn duplicado(n: i32) -> i32 {
    n * 2
}

fn intermedio() {
    let n = 5;
    duplicar_e_imprimir(n);
    println!("en intermedio: n sigue valiendo {n}");
    let n = duplicado(n); // se guarda el resultado
    println!("después de guardar el resultado: n = {n}");
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Un bloque puede producir un valor (su última línea sin `;`),
// y un nombre de dentro tapa al de fuera solo hasta la `}` (sombreado).
fn total_con_envio(precio: i32, cantidad: i32) -> i32 {
    let total = {
        let subtotal = precio * cantidad; // solo existe dentro del bloque
        let envio = 5;
        subtotal + envio
    };
    total
}

fn avanzado() {
    println!("total_con_envio(20, 3) = {}", total_con_envio(20, 3));

    let x = 1;
    {
        let x = 100; // otra `x`, que tapa a la de fuera
        println!("dentro del bloque: x = {x}");
    }
    println!("después del bloque: x = {x}");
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
    fn devolver_es_la_forma_de_sacar_un_valor() {
        let n = 5;
        let nuevo = duplicado(n);
        assert_eq!(n, 5); // el original no cambia
        assert_eq!(nuevo, 10);
    }

    #[test]
    fn un_bloque_produce_valor() {
        assert_eq!(total_con_envio(20, 3), 65);
    }

    #[test]
    fn el_sombreado_acaba_en_la_llave() {
        let x = 1;
        {
            let x = 100;
            assert_eq!(x, 100);
        }
        assert_eq!(x, 1);
    }
}
