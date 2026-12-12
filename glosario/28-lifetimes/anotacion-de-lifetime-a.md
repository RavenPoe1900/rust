# Anotación de lifetime (`'a`)

> Lección [28 · Lifetimes (tiempos de vida)](../../samples/28-lifetimes/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`'a` (un apóstrofo y un nombre) es una **anotación de lifetime**: una etiqueta que le dice al compilador **de qué referencias de entrada depende una referencia devuelta**.

```rust
fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

Se lee: "el resultado vale mientras vivan `x` e `y`". Sin ella no compila, porque el compilador no sabe si el resultado viene de `x` o de `y`.

Importante: `'a` **no alarga la vida de nada**. Solo describe una relación para que el compilador pueda comprobarla. Solo hace falta cuando hay ambigüedad; el resto lo deduce la elisión.

## Ejemplos

```rust
// "el resultado vive como mucho lo que viva la más corta de x e y"
fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// un struct que guarda una referencia también lo necesita
struct Extracto<'a> { parte: &'a str }
```

## Para profundizar

Una anotación de lifetime (`'a`) es un parámetro genérico que nombra una región para expresar **relaciones** entre las referencias de una firma o de un tipo. No cambia cuánto vive nada; solo describe al compilador las restricciones que debe verificar.

- **En funciones**: `fn f<'a>(x: &'a str, y: &str) -> &'a str` indica que el resultado está ligado a `x` y no a `y`. Quien llama puede liberar `y` mientras sigue usando el resultado.
- **En structs**: `struct Parser<'a> { input: &'a str }` indica que el struct no puede sobrevivir al texto que referencia.
- **En `impl`**: `impl<'a> Parser<'a> { ... }`. `'_` (*lifetime anónimo*) pide al compilador que lo infiera.
- **Bounds**: `T: 'a` significa que todas las referencias contenidas en `T` viven al menos `'a`.
