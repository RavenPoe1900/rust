# Test de integración

> Lección [32 · Testing](../../samples/32-testing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **test de integración** prueba una librería **desde fuera**, como la usaría otra persona. Va en la carpeta `tests/`, al lado de `src/`:

```text
src/lib.rs
tests/api.rs    ← test de integración
```

Cada archivo de `tests/` es un crate aparte: importa la librería por su nombre (`use calc::sumar;`) y **solo ve lo `pub`**. No necesita `#[cfg(test)]` ni `mod tests`.

Sirve para comprobar que la parte pública funciona en conjunto, sin depender de cómo está hecha por dentro. Solo existen para librerías (`lib.rs`), no para programas con solo `main.rs`.

## Ejemplos

```rust
// tests/calculadora.rs
use mi_crate::sumar;

#[test]
fn suma_publica() {
    assert_eq!(sumar(1, 1), 2);
}
```

## Para profundizar

Un test de integración ejercita el crate a través de su **API pública**, igual que lo haría un usuario externo. Cada archivo de `tests/` se compila como un crate independiente que depende de tu librería.

- **Visibilidad**: solo accede a lo que es `pub`. Esto valida el diseño de la API y detecta qué falta exponer.
- **Solo para librerías**: un crate exclusivamente binario no puede importarse desde `tests/`; de ahí la recomendación de dividir el código en `lib.rs` + `main.rs`.
- **Código compartido**: se coloca en `tests/common/mod.rs` (y no en `tests/common.rs`, que se trataría como otro archivo de tests).
- **Coste**: cada archivo es un binario que se enlaza por separado. En proyectos grandes conviene agruparlos en un único crate de tests con submódulos.
