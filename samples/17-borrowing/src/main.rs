//! Lección 17 · Referencias y borrowing (préstamos)
//! Rust Book: capítulos 4.2 y 4.3
//!
//! Reglas del borrow checker:
//!   1. En un momento dado puedes tener MUCHAS referencias `&T`  ó  UNA sola `&mut T`.
//!   2. Las referencias siempre deben ser válidas (nunca apuntan a memoria liberada).

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// `&` presta el valor sin moverlo. El dueño sigue siendo quien llama.
// Tip: acepta `&str` en vez de `&String`: funciona con ambos.
fn longitud(s: &str) -> usize {
    s.len()
}

fn basico() {
    let s = String::from("hola");
    let n = longitud(&s); // prestamos `s`
    println!("'{s}' tiene {n} bytes"); // ✅ `s` sigue siendo nuestra
    println!("literal: {}", longitud("también acepta literales"));
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// `&mut` presta con permiso de modificar.
fn agregar_saludo(s: &mut String) {
    s.push_str(", mundo");
}

fn duplicar_todos(nums: &mut [i32]) {
    for n in nums.iter_mut() {
        *n *= 2; // `*` desreferencia: accede al valor apuntado
    }
}

fn intermedio() {
    let mut s = String::from("hola");
    agregar_saludo(&mut s);
    println!("{s}");

    let r1 = &s;
    let r2 = &s; // ✅ varias referencias inmutables
    println!("{r1} / {r2}");
    // Las referencias "mueren" en su último uso (NLL), así que ahora sí podemos:
    let r3 = &mut s;
    r3.push('!');
    println!("{r3}");

    // ❌ Esto NO compila: una &mut mientras existe una & que se sigue usando
    // let a = &s;
    // let b = &mut s;
    // println!("{a}");     // error[E0502]

    let mut v = [1, 2, 3];
    duplicar_todos(&mut v);
    println!("{v:?}");
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Slices: referencias a una PARTE de una colección. `&str` es un slice de String.
fn primera_palabra(s: &str) -> &str {
    for (i, &byte) in s.as_bytes().iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

fn suma(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

// El compilador evita referencias colgantes ("dangling"):
// fn colgante() -> &String {     // ❌ error[E0106]: missing lifetime specifier
//     let s = String::from("x");
//     &s                         // `s` se libera al salir → la referencia sería inválida
// }
// Solución: devolver el valor con propiedad (`String`).

fn avanzado() {
    let frase = String::from("hola mundo rust");
    let palabra = primera_palabra(&frase);
    // frase.clear();   // ❌ no se puede: `palabra` todavía presta `frase`
    println!("primera palabra: {palabra}");

    let numeros = [10, 20, 30, 40, 50];
    println!("suma de [1..4]: {}", suma(&numeros[1..4])); // 20+30+40
    println!("primeros 2: {:?}, últimos 2: {:?}", &numeros[..2], &numeros[3..]);

    // Cuidado: los índices de &str son en BYTES, no en caracteres.
    let saludo = "¡Hola!";
    println!("'¡' ocupa {} bytes", '¡'.len_utf8()); // 2
    // &saludo[0..1]   // ❌ panic: no es un límite de carácter
    println!("{}", &saludo[2..]); // "Hola!"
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
    fn prestar_no_mueve() {
        let s = String::from("abc");
        assert_eq!(longitud(&s), 3);
        assert_eq!(s, "abc"); // seguimos siendo dueños
    }

    #[test]
    fn prestamo_mutable() {
        let mut s = String::from("hola");
        agregar_saludo(&mut s);
        assert_eq!(s, "hola, mundo");

        let mut v = vec![1, 2];
        duplicar_todos(&mut v);
        assert_eq!(v, [2, 4]);
    }

    #[test]
    fn slices() {
        assert_eq!(primera_palabra("hola mundo"), "hola");
        assert_eq!(primera_palabra("sola"), "sola");
        assert_eq!(primera_palabra(""), "");
        assert_eq!(suma(&[1, 2, 3][..2]), 3);
    }
}
