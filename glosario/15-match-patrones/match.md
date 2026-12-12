# `match`

> Lección [15 · match, patrones y let else](../../samples/15-match-patrones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`match` compara un valor con una lista de opciones (**brazos**) y ejecuta la primera que coincide. Es como el `switch` de otros lenguajes, pero más potente:

```rust
let nombre = match dia {
    1 => "lunes",
    2 => "martes",
    _ => "otro",      // _ = cualquier otro valor
};
```

- **Produce un valor**, que se puede guardar en una variable.
- **Obliga a cubrir todos los casos**: si algún valor posible no tiene brazo, no compila.
- Cada opción puede ser un valor, varios (`1 | 2`), un rango (`1..=9`), una tupla o llevar una condición extra (`x if x < 0`).

## Ejemplos

```rust
let nota = 7;
let texto = match nota {
    10 => "matrícula",
    9 | 8 => "sobresaliente",
    5..=7 => "aprobado",
    _ => "suspenso",          // `_` = cualquier otro valor
};
```

## Para profundizar

`match` evalúa una expresión (el *scrutinee*) y la compara secuencialmente con una lista de brazos `patrón => expresión`; se ejecuta el primero que encaja. Es una expresión y el compilador exige que sea **exhaustiva**.

- **Guardas**: `patrón if condición =>` añade una condición arbitraria (las guardas no cuentan para la exhaustividad).
- **Enlaces**: `n @ 1..=9` captura el valor que encajó con un subpatrón.
- **Modos de enlace**: si el *scrutinee* es una referencia, los enlaces se toman automáticamente por referencia (*match ergonomics*), sin mover el valor.
- **Compilación eficiente**: el compilador lo traduce a tablas de saltos o árboles de decisión, y avisa de brazos inalcanzables.
