# Sentencia

> Lección [02 · Funciones](../../samples/02-funciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **sentencia** es una instrucción que **hace algo** pero no produce un valor que puedas guardar.

- `let x = 5;` es una sentencia: crea una variable, pero en sí misma no "vale" nada.
- `println!("hola");` es una sentencia: imprime, y el `;` final descarta cualquier valor.

La diferencia importa por el `;`: si lo pones al final de una expresión, la conviertes en sentencia y su valor se pierde. Por eso la última línea de una función, la que se devuelve, va **sin** `;`.

## Ejemplos

```rust
let x = 5;   // sentencia: declara, no "vale" nada
x + 1;       // expresión convertida en sentencia: el 6 se pierde
```

## Para profundizar

Una sentencia (*statement*) es una construcción que se ejecuta por sus efectos y no produce un valor utilizable. En Rust hay dos clases: las **declaraciones** (`let`, `fn`, `struct`...) y las **sentencias de expresión** (una expresión seguida de `;`).

- **El `;` descarta el valor**: convierte `expr` en una sentencia de tipo `()`. Por eso un `;` de más en la última línea de una función provoca un error de tipos (`expected i32, found ()`).
- **`let` no es una expresión**: no se puede escribir `let a = (let b = 5);`.
- **Aviso del compilador**: descartar un valor marcado con `#[must_use]` (como un `Result`) produce un *warning*.
