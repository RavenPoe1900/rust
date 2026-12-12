# Rango

> Lección [14 · Bucles y rangos](../../samples/14-bucles-rangos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **rango** es una secuencia de números consecutivos:

- `1..4` → 1, 2, 3 (el final **no** se incluye);
- `1..=3` → 1, 2, 3 (el final **sí** se incluye);
- `(1..=3).rev()` → 3, 2, 1 (al revés).

Se usan sobre todo para repetir algo un número de veces (`for i in 1..=10`), para tomar un trozo de una lista (`&lista[1..3]`) y en los patrones de `match` (`13..=17 => "adolescente"`).

## Ejemplos

```rust
for i in 0..3 { print!("{i} "); }   // 0 1 2
for i in 1..=3 { print!("{i} "); }  // 1 2 3
for i in (1..=3).rev() { print!("{i} "); } // 3 2 1
```

## Para profundizar

Los rangos son tipos de la librería estándar que representan un intervalo: `a..b` (`Range`, semiabierto), `a..=b` (`RangeInclusive`), `a..` (`RangeFrom`), `..b` (`RangeTo`) y `..` (`RangeFull`).

- **Iteración**: los rangos de enteros y `char` implementan `Iterator`, con adaptadores como `.rev()` y `.step_by(n)`.
- **Indexación**: se usan para obtener *slices*: `&v[1..3]`, `&s[..4]`, `&v[2..]`.
- **Patrones**: en `match` se admiten rangos inclusivos (`1..=9`) y semiabiertos (`..0`).
- **Utilidades**: `(0..10).contains(&x)` comprueba pertenencia; un rango vacío o invertido (`5..2`) no produce elementos (no es un error).
