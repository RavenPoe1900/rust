# Elisión de lifetimes

> Lección [28 · Lifetimes (tiempos de vida)](../../samples/28-lifetimes/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

La **elisión** son unas reglas con las que el compilador **deduce los lifetimes solo**, para que no tengas que escribir `'a` en los casos obvios:

1. cada referencia de entrada recibe su propio lifetime;
2. si hay **una sola** referencia de entrada, la salida recibe ese lifetime;
3. en un método con `&self`, la salida recibe el lifetime de `self`.

```rust
fn primera_palabra(texto: &str) -> &str { ... }
// el compilador lo entiende como:
fn primera_palabra<'a>(texto: &'a str) -> &'a str { ... }
```

Por eso llevas todo el curso usando referencias sin escribir lifetimes. Solo te los pide cuando, después de aplicar las reglas, sigue habiendo dudas.

## Ejemplos

```rust
fn primera_palabra(s: &str) -> &str {          // lo que escribes
    s.split(' ').next().unwrap_or("")
}
// fn primera_palabra<'a>(s: &'a str) -> &'a str  // lo que entiende el compilador
```

## Para profundizar

La elisión es un conjunto de reglas deterministas con las que el compilador asigna lifetimes a las firmas sin anotaciones explícitas. Cubren la mayoría de los casos reales.

1. Cada referencia de entrada recibe su propio parámetro de lifetime.
2. Si hay **exactamente una** referencia de entrada, su lifetime se asigna a todas las referencias de salida.
3. Si hay un receptor `&self` o `&mut self`, su lifetime se asigna a todas las referencias de salida.

- **Cuándo hay que anotar**: si las reglas no determinan el lifetime de salida (por ejemplo, dos referencias de entrada y ningún `self`), el compilador exige la anotación (`E0106`).
- **Aplicación sin inferencia**: la elisión se aplica de forma mecánica; si el resultado no es lo que se quería (devolver algo ligado a un argumento y no a `self`), hay que anotar explícitamente.
