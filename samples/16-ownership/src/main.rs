//! Lección 16 · Ownership (propiedad)
//! Rust Book: capítulo 4.1
//!
//! Las 3 reglas:
//!   1. Cada valor tiene UN dueño (owner).
//!   2. Solo puede haber un dueño a la vez.
//!   3. Cuando el dueño sale de scope, el valor se libera (drop).
//!
//! Así Rust gestiona memoria SIN recolector de basura y SIN `free` manual.

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
fn basico() {
    // String vive en el HEAP. Al asignarla a otra variable, la propiedad se MUEVE.
    let a = String::from("hola");
    let b = a; // MOVE: `a` deja de ser válida
    // println!("{a}");          // ❌ error[E0382]: borrow of moved value: `a`
    println!("b = {b}");

    // `.clone()` copia los datos del heap: ahora hay dos dueños de dos valores distintos.
    let c = b.clone();
    println!("b = {b}, c = {c}");

    // Tipos simples (enteros, bool, char, f64, tuplas de ellos) son `Copy`:
    // viven en el STACK y se copian en vez de moverse.
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}"); // ✅ ambos válidos
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Pasar un valor a una función también lo MUEVE.
fn tomar(s: String) -> usize {
    s.len()
} // aquí `s` sale de scope → se libera la memoria

// Una función puede devolver la propiedad.
fn tomar_y_devolver(mut s: String) -> String {
    s.push('!');
    s // se mueve hacia quien llama
}

fn crear() -> String {
    String::from("nuevo") // la propiedad sale de la función
}

fn intermedio() {
    let s = String::from("rust");
    let largo = tomar(s);
    // println!("{s}");          // ❌ `s` se movió dentro de `tomar`
    println!("largo = {largo}");

    let s2 = tomar_y_devolver(String::from("hola"));
    println!("s2 = {s2}");
    println!("crear() = {}", crear());
    // Pasar y devolver todo el tiempo es incómodo → la solución son las
    // REFERENCIAS (lección 17).
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// `Drop` permite ejecutar código cuando un valor se libera. Muestra el orden real.
struct Ruidoso(&'static str);

impl Drop for Ruidoso {
    fn drop(&mut self) {
        println!("  drop({})", self.0);
    }
}

fn avanzado() {
    let _a = Ruidoso("a");
    {
        let _b = Ruidoso("b");
        println!("  fin del bloque interno");
    } // ← drop(b)
    let c = Ruidoso("c");
    drop(c); // liberar antes de tiempo con `std::mem::drop`
    let _d = Ruidoso("d");
    let _e = Ruidoso("e");
    println!("  fin de avanzado()");
} // ← drop en orden INVERSO a la creación: e, d, a

// Mover fuera de un Vec: no se puede "sacar" un elemento por índice,
// porque dejaría un hueco. Opciones: clonar, `remove`, `swap_remove` o `std::mem::take`.
fn sacar_primero(mut v: Vec<String>) -> (String, Vec<String>) {
    let primero = v.remove(0);
    (primero, v)
}

fn main() {
    println!("── básico ──");
    basico();
    println!("── intermedio ──");
    intermedio();
    println!("── avanzado ──");
    avanzado();
    let (p, resto) = sacar_primero(vec!["x".into(), "y".into()]);
    println!("primero = {p}, resto = {resto:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mover_y_devolver() {
        let s = tomar_y_devolver(String::from("hey"));
        assert_eq!(s, "hey!");
        assert_eq!(tomar(s), 4);
    }

    #[test]
    fn clone_es_independiente() {
        let a = String::from("a");
        let mut b = a.clone();
        b.push('b');
        assert_eq!(a, "a");
        assert_eq!(b, "ab");
    }

    #[test]
    fn mem_take_deja_valor_por_defecto() {
        let mut v = vec![String::from("x")];
        let sacado = std::mem::take(&mut v[0]);
        assert_eq!(sacado, "x");
        assert_eq!(v[0], ""); // String::default()
    }

    #[test]
    fn sacar_del_vec() {
        let (p, r) = sacar_primero(vec!["1".into(), "2".into()]);
        assert_eq!(p, "1");
        assert_eq!(r, vec!["2".to_string()]);
    }
}
