# Visibilidad (`pub`)

> Lección [22 · Módulos y visibilidad](../../samples/22-modulos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

En Rust **todo es privado por defecto**: una función, un struct o un campo solo se puede usar dentro del módulo donde está (y en los módulos que tiene dentro). Para usarlo desde fuera hay que ponerle **`pub`** delante.

```rust
mod saludos {
    pub fn hola() {}      // se puede usar desde fuera
    fn secreto() {}       // solo desde dentro de saludos
}
```

Es como un restaurante: lo `pub` es la carta que ve el cliente; lo privado es la cocina. Así puedes cambiar la cocina sin romper nada fuera.

Variantes: `pub(crate)` (visible en todo tu crate) y `pub(super)` (visible en el módulo padre). Equivale a `export` en JS.

## Ejemplos

```rust
// src/inventario.rs
pub struct Producto {
    pub nombre: String,   // accesible desde fuera
    stock: u32,           // privado: solo este módulo lo toca
}

impl Producto {
    pub fn new(nombre: &str) -> Self { Producto { nombre: nombre.into(), stock: 0 } }
}
```

## Para profundizar

Todo elemento es privado por defecto. Los modificadores de visibilidad amplían su accesibilidad:

- **`pub`**: visible para cualquiera que pueda acceder al módulo que lo contiene.
- **`pub(crate)`**: visible en todo el crate, pero no forma parte de la API pública.
- **`pub(super)`**: visible en el módulo padre.
- **`pub(in ruta)`**: visible en un módulo ancestro concreto.

- **Granularidad**: la visibilidad se aplica por elemento y por campo. Un `pub struct` con campos privados no puede construirse fuera de su módulo, lo que obliga a pasar por un constructor que mantiene las invariantes.
- **Re-exportación**: `pub use` expone un elemento desde otra ruta, separando la estructura interna de la API pública (*facade*).
- **Lint**: `unreachable_pub` avisa de elementos `pub` que en realidad no son accesibles desde fuera del crate.
