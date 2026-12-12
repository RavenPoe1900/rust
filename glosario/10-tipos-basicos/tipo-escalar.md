# Tipo escalar

> Lección [10 · Tipos básicos: enteros, decimales, bool y char](../../samples/10-tipos-basicos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **tipo escalar** guarda **un solo valor**. Rust tiene cuatro familias:

- **Enteros** (sin decimales): `i32`, `u8`, `i64`... Los que empiezan por `i` admiten negativos; los que empiezan por `u`, no. El número indica cuántos bits ocupan.
- **Decimales**: `f64` (el normal) y `f32`.
- **Booleanos**: `bool`, que solo puede ser `true` o `false`.
- **Caracteres**: `char`, un solo carácter entre comillas simples: `'a'`, `'ñ'`, `'🦀'`.

## Ejemplos

```rust
let temperatura: i32 = -5;
let bytes: u8 = 255;        // u8 va de 0 a 255
let precio: f64 = 19.99;
let listo: bool = false;
let letra: char = 'ñ';
```

## Para profundizar

Los tipos escalares son los primitivos que representan un único valor y tienen tamaño fijo conocido al compilar. Todos implementan `Copy`.

- **Enteros**: `i8`–`i128` (complemento a dos) y `u8`–`u128`, más `isize`/`usize`, con el tamaño de un puntero de la plataforma. `usize` es el tipo de los índices y las longitudes.
- **Coma flotante**: `f32` y `f64` (IEEE-754). No implementan `Eq` ni `Ord` porque `NaN != NaN`, así que no sirven directamente como clave de `HashMap` ni para ordenar con `sort()`.
- **`bool`** (1 byte, solo `true`/`false`) y **`char`** (4 bytes, un *Unicode scalar value*, no un byte).
- **Literales**: sufijos de tipo (`5u8`, `2.0f32`) y separadores (`1_000_000`, `0xFF`, `0b1010`).
