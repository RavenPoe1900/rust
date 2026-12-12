# Test unitario

> Lección [32 · Testing](../../samples/32-testing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **test unitario** comprueba **una pieza pequeña** (una función) por separado. En Rust se escribe en el mismo archivo que el código, al final, dentro de un módulo de tests:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_dos_positivos() {
        assert_eq!(sumar(2, 3), 5);
    }
}
```

`#[cfg(test)]` hace que ese módulo solo se compile al ejecutar `cargo test`. `use super::*;` trae las funciones del archivo. Como `tests` es un módulo hijo, **puede probar funciones privadas**.

## Ejemplos

```rust
fn sumar(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_dos_numeros() {
        assert_eq!(sumar(2, 3), 5);
    }
}
```

## Para profundizar

Un test unitario verifica una unidad pequeña (una función o un módulo) de forma aislada. En Rust se escribe junto al código, en un submódulo `#[cfg(test)] mod tests` que solo se compila con `cargo test`, por lo que no aumenta el tamaño del binario final.

- **Acceso a lo privado**: al ser un submódulo, `use super::*` le da acceso a los elementos privados del módulo padre.
- **Ejecución**: el *harness* de libtest ejecuta los tests **en paralelo** en varios hilos y captura su salida estándar (`-- --nocapture` para verla y `--test-threads=1` para ejecutarlos en serie).
- **Filtrado**: `cargo test nombre` ejecuta solo los tests que contienen ese texto; `#[ignore]` excluye tests lentos, que se ejecutan con `-- --ignored`.
- **Resultado**: un test pasa si no hace panic, o si devuelve `Ok(())` cuando su firma es `-> Result<(), E>` (lo que permite usar `?`).
