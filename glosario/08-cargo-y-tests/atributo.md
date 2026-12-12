# Atributo

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **atributo** es una etiqueta entre `#[ ]` que se pone encima de un trozo de código para darle instrucciones al compilador sobre él.

Los que verás primero:

- `#[test]`: "esta función es un test".
- `#[cfg(test)]`: "compila esto solo cuando se ejecuten los tests".
- `#[derive(Debug)]`: "genera automáticamente el código para poder imprimir este tipo con `{:?}`".

Se parecen a los decoradores de TypeScript (`@Injectable()`), pero los procesa el compilador.

## Ejemplos

```rust
#[derive(Debug)]        // genera el código para imprimir con {:?}
struct Punto { x: i32 }

#[test]                 // esta función es un test
fn suma_funciona() { assert_eq!(1 + 1, 2); }

#[cfg(test)]            // este módulo solo se compila al hacer `cargo test`
mod tests {}
```

## Para profundizar

Un atributo es metadato declarativo que se aplica a un elemento (función, struct, módulo, campo, crate) y que el compilador o las macros procedurales interpretan. Existen atributos externos (`#[...]`, afectan al elemento siguiente) e internos (`#![...]`, afectan al elemento que los contiene, típicamente el crate).

- **Compilación condicional**: `#[cfg(test)]`, `#[cfg(target_os = "linux")]`, `#[cfg(feature = "x")]` incluyen o excluyen código antes del análisis.
- **Generación de código**: `#[derive(...)]` y los atributos de macros procedurales (`#[tokio::main]`, `#[serde(rename = "...")]`).
- **Diagnósticos y optimización**: `#[allow(dead_code)]`, `#[deny(warnings)]`, `#[must_use]`, `#[inline]`, `#[deprecated]`.
