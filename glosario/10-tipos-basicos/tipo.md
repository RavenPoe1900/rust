# Tipo

> Lección [10 · Tipos básicos: enteros, decimales, bool y char](../../samples/10-tipos-basicos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **tipo** de un valor dice **qué clase de dato** es: un número entero, un número con decimales, un texto, verdadero o falso... Decide cuánta memoria ocupa y qué operaciones se pueden hacer con él (puedes dividir números, pero no textos).

Rust es muy estricto: **nunca convierte un tipo en otro sin que se lo pidas**. `1 + "1"` no compila, mientras que en JavaScript daría `"11"`. Así se evitan errores silenciosos.

## Ejemplos

```rust
let n: i32 = 10;
let activo: bool = true;
let nombre: String = String::from("Ana");
// n + nombre  → ERROR: no se puede sumar i32 y String
```

## Para profundizar

Un tipo define el conjunto de valores posibles, su representación en memoria (tamaño y alineación) y las operaciones permitidas. Rust tiene un sistema de tipos **estático, fuerte y nominal**.

- **Estático**: todos los tipos se conocen al compilar.
- **Fuerte**: no hay conversiones implícitas entre tipos numéricos ni coerciones como las de JS (`1 + "1"`). Las conversiones son explícitas: `as` para primitivos, `From`/`Into` y `TryFrom` para el resto.
- **Nominal**: dos structs con los mismos campos son tipos distintos. Esto permite el patrón *newtype* (`struct UserId(u64)`), que evita mezclar valores con la misma representación pero distinto significado.
