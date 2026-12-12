# Snapshot test

> Lección [46 · Testing en Loco](../../loco/lecciones/46-testing.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **snapshot test** (test de instantánea) guarda la salida completa de algo en un archivo la primera vez y, en las siguientes ejecuciones, comprueba que **no ha cambiado**. Si cambia, muestra la diferencia; si el cambio es intencionado, se acepta la nueva instantánea. En Rust se hace con el crate `insta` (`insta::assert_snapshot!(valor)`).

## Ejemplos

```rust
let res = request.get("/api/productos/1").await;
insta::assert_snapshot!(res.text());
// 1.ª vez: crea tests/requests/snapshots/lista_productos.snap
// siguientes: falla si la respuesta es distinta
```

## Para profundizar

Un *snapshot test* serializa la salida de una operación y la compara con una versión aprobada guardada en el repositorio. La primera ejecución crea la instantánea; las siguientes fallan si la salida cambia.

- **Herramienta**: el crate `insta` (`assert_snapshot!`, `assert_json_snapshot!`, `assert_debug_snapshot!`). `cargo insta review` permite revisar los cambios de forma interactiva y aceptarlos o rechazarlos.
- **Datos no deterministas**: los IDs, las fechas o los tokens se *redactan* (`with_settings!({ filters => ... })` o redacciones por ruta JSON) para que la instantánea sea estable.
- **Ventajas**: cobertura amplia de salidas complejas con poco código; los cambios quedan visibles en el *code review*.
- **Riesgo**: aceptar instantáneas sin revisarlas convierte un bug en el comportamiento "esperado".
