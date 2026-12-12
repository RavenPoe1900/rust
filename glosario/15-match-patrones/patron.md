# Patrón

> Lección [15 · match, patrones y let else](../../samples/15-match-patrones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **patrón** describe la **forma** que debe tener un valor. Sirve para dos cosas a la vez: **comprobar** si el valor encaja y **sacar** partes de él a variables.

- En `match punto { (0, y) => ... }`, el patrón `(0, y)` comprueba que el primer valor sea 0 y guarda el segundo en `y`.
- En `let (nombre, edad) = persona;`, el patrón desarma la tupla en dos variables.

Elementos que puede tener: valores exactos (`3`), alternativas (`1 | 2`), rangos (`1..=9`), `_` (cualquier cosa, sin guardarla) y nombres (`x`, cualquier cosa, guardándola).

## Ejemplos

```rust
let punto = (0, 5);
match punto {
    (0, 0) => println!("origen"),
    (0, y) => println!("en el eje Y, y = {y}"), // desarma y guarda y
    (x, _) => println!("x = {x}"),
}

let (a, b) = punto; // `let` también usa patrones
```

## Para profundizar

Un patrón describe la forma de un valor para comprobarla y, a la vez, extraer partes de él (desestructuración). Aparecen en `let`, parámetros de funciones y closures, `match`, `if let`, `while let` y `for`.

- **Refutables vs irrefutables**: `let` y los parámetros exigen patrones irrefutables (siempre encajan, como `(a, b)`). `if let` y `match` admiten refutables (`Some(x)`). `let ... else` permite usar uno refutable con salida obligatoria.
- **Sintaxis**: literales, rangos, `_` (comodín sin enlace), `..` (resto de campos o elementos), `|` (alternativas), `@` (enlace más subpatrón), `ref`/`ref mut`, y patrones de slice `[primero, .., ultimo]`.
- **Movimiento**: desestructurar un valor propio puede moverlo de forma parcial; para no hacerlo se desestructura una referencia.
