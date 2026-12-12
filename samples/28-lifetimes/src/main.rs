//! Lección 28 · Lifetimes (tiempos de vida)
//! Rust Book: capítulo 10.3
//!
//! Un lifetime (`'a`) NO cambia cuánto vive un valor: solo le DESCRIBE al
//! compilador cómo se relacionan las referencias entre sí, para que pueda
//! comprobar que ninguna apunta a memoria ya liberada.

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Sin `'a` esto no compila: el compilador no sabe si el resultado viene de `x` o de `y`.
// `'a` dice: "el resultado vive como mucho lo que viva la MÁS CORTA de las dos".
fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn basico() {
    let a = String::from("rust");
    let resultado;
    {
        let b = String::from("lifetimes");
        resultado = mas_largo(&a, &b);
        println!("más largo: {resultado}"); // ✅ `b` sigue viva aquí
    }
    // println!("{resultado}");  // ❌ error[E0597]: `b` does not live long enough
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Structs que GUARDAN referencias necesitan lifetime: la struct no puede
// vivir más que el texto al que apunta.
#[derive(Debug)]
struct Extracto<'a> {
    parte: &'a str,
}

impl<'a> Extracto<'a> {
    fn new(texto: &'a str) -> Self {
        let primera_frase = texto.split('.').next().unwrap_or("");
        Extracto { parte: primera_frase }
    }

    // Reglas de ELISIÓN: con `&self`, el lifetime de salida es el de `self`,
    // así que no hace falta escribirlo.
    fn palabras(&self) -> usize {
        self.parte.split_whitespace().count()
    }
}

// Elisión: con UN solo parámetro referencia, el compilador lo deduce.
// Equivale a: fn primera_letra<'a>(s: &'a str) -> &'a str
fn primera_letra(s: &str) -> &str {
    s.get(..1).unwrap_or("")
}

fn intermedio() {
    let novela = String::from("Llámame Ismael. Hace algunos años...");
    let e = Extracto::new(&novela);
    println!("{e:?} → {} palabras", e.palabras());
    // drop(novela);            // ❌ no se puede: `e` todavía la usa
    println!("primera letra: {}", primera_letra(&novela));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Varios lifetimes, `'static` y un mini-parser que no copia memoria (zero-copy).

// El resultado solo depende de `x`, así que `y` puede tener otro lifetime.
fn primero<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

// `'static`: vive todo el programa (literales de texto, constantes).
const SALUDO: &'static str = "hola";

// Parser zero-copy: los tokens son slices del texto original, sin String nuevos.
struct Tokenizador<'a> {
    resto: &'a str,
}

impl<'a> Tokenizador<'a> {
    fn new(texto: &'a str) -> Self {
        Self { resto: texto }
    }

    // Devuelve `&'a str` (atado al TEXTO), no `&str` atado a `&mut self`:
    // así los tokens sobreviven aunque el tokenizador se descarte.
    fn siguiente(&mut self) -> Option<&'a str> {
        let recortado = self.resto.trim_start();
        if recortado.is_empty() {
            return None;
        }
        let fin = recortado.find(' ').unwrap_or(recortado.len());
        let (token, resto) = recortado.split_at(fin);
        self.resto = resto;
        Some(token)
    }
}

fn tokenizar(texto: &str) -> Vec<&str> {
    let mut t = Tokenizador::new(texto);
    let mut tokens = Vec::new();
    while let Some(tok) = t.siguiente() {
        tokens.push(tok);
    }
    tokens // `t` se descarta aquí, pero los tokens siguen siendo válidos
}

fn avanzado() {
    let temporal = String::from("temporal");
    println!("{}", primero("fijo", &temporal));
    println!("{SALUDO} es 'static");
    let codigo = String::from("let x =   42 ;");
    println!("tokens: {:?}", tokenizar(&codigo));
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
    fn mas_largo_funciona() {
        assert_eq!(mas_largo("ab", "abc"), "abc");
        assert_eq!(mas_largo("igual", "igual"), "igual");
    }

    #[test]
    fn extracto() {
        let e = Extracto::new("Uno dos. Tres");
        assert_eq!(e.parte, "Uno dos");
        assert_eq!(e.palabras(), 2);
    }

    #[test]
    fn tokenizador_zero_copy() {
        let texto = String::from("  a bb   ccc ");
        let tokens = tokenizar(&texto);
        assert_eq!(tokens, vec!["a", "bb", "ccc"]);
        // los tokens apuntan DENTRO de `texto` (misma memoria):
        let rango = texto.as_ptr() as usize..texto.as_ptr() as usize + texto.len();
        assert!(rango.contains(&(tokens[0].as_ptr() as usize)));
    }
}
