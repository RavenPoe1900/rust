# Doc test

> Lección [32 · Testing](../../samples/32-testing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **doc test** es un ejemplo de código escrito dentro de la documentación (comentarios `///`) que **`cargo test` ejecuta como un test**:

````rust
/// Suma dos números.
///
/// ```
/// assert_eq!(calc::sumar(2, 2), 4);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 { a + b }
````

Así los ejemplos de la documentación nunca se quedan anticuados: si dejan de funcionar, `cargo test` falla.

El ejemplo se compila como código de fuera de la librería, así que hay que usar el nombre del crate (`calc::sumar`) y solo puede usar lo `pub`.

## Ejemplos

````rust
/// Suma dos números.
///
/// ```
/// assert_eq!(mi_crate::sumar(2, 2), 4);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 { a + b }
````

## Para profundizar

Un *doc test* es un bloque de código dentro de un comentario de documentación (`///` o `//!`) que `cargo test` extrae, compila como un crate independiente y ejecuta. Así la documentación sirve de ejemplo y de prueba a la vez.

- **Contexto**: cada bloque se envuelve en un `fn main` y solo puede usar la API pública del crate.
- **Anotaciones del bloque**: `ignore`, `no_run` (compila pero no ejecuta), `should_panic`, `compile_fail` (verifica que algo **no** compila) y `text` (no es código).
- **Líneas ocultas**: las que empiezan por `# ` se compilan pero no aparecen en la documentación generada, útil para la preparación del ejemplo.
- **Alcance**: solo se ejecutan en crates de librería, no en binarios.
