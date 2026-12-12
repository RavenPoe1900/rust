//! Lección 19 · Enums, Option y match
//! Rust Book: capítulo 6
//!
//! Un enum es un tipo que puede ser UNA de varias variantes.
//! A diferencia de TypeScript, cada variante puede llevar datos distintos.
//! Rust NO tiene `null`: usa `Option<T>` (Some(valor) | None).

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
#[derive(Debug, Clone, Copy, PartialEq)]
enum Moneda {
    Centavo,
    Peso,
    Dolar,
}

fn valor_en_centavos(m: Moneda) -> u32 {
    // `match` es exhaustivo: si añades una variante, el compilador
    // te avisa en TODOS los match que no la cubren.
    match m {
        Moneda::Centavo => 1,
        Moneda::Peso => 100,
        Moneda::Dolar => 1800,
    }
}

fn basico() {
    for m in [Moneda::Centavo, Moneda::Peso, Moneda::Dolar] {
        println!("{m:?} = {} centavos", valor_en_centavos(m));
    }
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Variantes con datos: unidad, struct anónimo, tupla.
#[derive(Debug)]
enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
    CambiarColor(u8, u8, u8),
}

impl Mensaje {
    fn describir(&self) -> String {
        match self {
            Mensaje::Salir => "salir".to_string(),
            Mensaje::Mover { x, y } => format!("mover a ({x}, {y})"),
            Mensaje::Escribir(texto) => format!("escribir '{texto}'"),
            Mensaje::CambiarColor(r, g, b) => format!("color #{r:02x}{g:02x}{b:02x}"),
        }
    }
}

// Option<T>: el valor puede no existir. Hay que tratar el caso None explícitamente.
fn dividir(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

fn sumar_uno(x: Option<i32>) -> Option<i32> {
    match x {
        Some(n) => Some(n + 1),
        None => None,
    }
}

fn intermedio() {
    let mensajes = [
        Mensaje::Salir,
        Mensaje::Mover { x: 3, y: -1 },
        Mensaje::Escribir("hola".into()),
        Mensaje::CambiarColor(255, 128, 0),
    ];
    for m in &mensajes {
        println!("{}", m.describir());
    }
    println!("10/2 = {:?}, 1/0 = {:?}", dividir(10.0, 2.0), dividir(1.0, 0.0));
    println!("sumar_uno(Some(5)) = {:?}", sumar_uno(Some(5)));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Atajos: `if let`, `let else`, `while let`, `matches!` y combinadores de Option.
fn avanzado() {
    let config: Option<u16> = Some(8080);

    // `if let`: cuando solo te importa un caso.
    if let Some(puerto) = config {
        println!("puerto configurado: {puerto}");
    }

    // Combinadores: evitan escribir match a mano.
    let puerto = config.unwrap_or(3000); // valor por defecto
    let doble = config.map(|p| p * 2); // transforma si es Some
    let valido = config.filter(|&p| p > 1024); // conserva si cumple
    let texto = config.map_or("sin puerto".to_string(), |p| format!(":{p}"));
    println!("{puerto} {doble:?} {valido:?} {texto}");

    // `?` también funciona con Option dentro de funciones que devuelven Option.
    fn primer_char_mayus(s: &str) -> Option<char> {
        let c = s.chars().next()?; // si es None, devuelve None de inmediato
        Some(c.to_ascii_uppercase())
    }
    println!("{:?} {:?}", primer_char_mayus("rust"), primer_char_mayus(""));

    // `while let`: repetir mientras el patrón coincida.
    let mut pila = vec![1, 2, 3];
    while let Some(tope) = pila.pop() {
        print!("{tope} ");
    }
    println!();

    // `matches!`: devuelve bool si el valor coincide con el patrón.
    let m = Mensaje::Mover { x: 0, y: 5 };
    println!("¿mueve en vertical? {}", matches!(m, Mensaje::Mover { x: 0, .. }));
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
    fn monedas() {
        assert_eq!(valor_en_centavos(Moneda::Peso), 100);
    }

    #[test]
    fn mensajes() {
        assert_eq!(Mensaje::Mover { x: 1, y: 2 }.describir(), "mover a (1, 2)");
        assert_eq!(Mensaje::CambiarColor(255, 0, 16).describir(), "color #ff0010");
    }

    #[test]
    fn option() {
        assert_eq!(dividir(9.0, 3.0), Some(3.0));
        assert_eq!(dividir(1.0, 0.0), None);
        assert_eq!(sumar_uno(None), None);
        assert_eq!(Some(2).map(|x| x * 10), Some(20));
        assert_eq!(None::<i32>.unwrap_or(7), 7);
    }
}
