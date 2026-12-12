# Módulo

> Lección [22 · Módulos y visibilidad](../../samples/22-modulos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **módulo** es un grupo de código con nombre dentro de un crate: guarda funciones, structs, enums y otros módulos relacionados. Es como un cajón con etiqueta dentro de un armario (el crate).

Sirve para tres cosas:

- **organizar** el código en partes (`usuarios`, `productos`, `pagos`);
- que dos cosas puedan **llamarse igual** sin chocar (`usuarios::crear` y `productos::crear`);
- **esconder** lo que es de uso interno (todo es privado salvo lo que lleva `pub`).

Se crea con `mod nombre { ... }` en el mismo archivo, o con `mod nombre;`, que carga el archivo `nombre.rs`. Un archivo que nadie declara con `mod` no se compila.

## Ejemplos

```rust
// src/main.rs
mod inventario;            // carga src/inventario.rs

fn main() {
    let p = inventario::Producto::new("lápiz");
}
```

## Para profundizar

Un módulo es una unidad de organización y de **encapsulación** dentro de un crate: define un espacio de nombres y una frontera de privacidad. El árbol de módulos se declara explícitamente desde la raíz del crate con `mod`.

- **Resolución de archivos**: `mod a;` busca `a.rs` o `a/mod.rs` junto al archivo actual. Los submódulos de `a` se colocan en `a/` (estilo moderno: `a.rs` + `a/b.rs`).
- **Módulos en línea**: `mod tests { ... }` define el módulo en el propio archivo (habitual con `#[cfg(test)]`).
- **Diferencia con ES modules**: un archivo no es un módulo hasta que se declara con `mod`, y los módulos no se cargan en ejecución; todo se resuelve al compilar.
- **Privacidad**: un elemento privado es visible en su módulo y en todos sus descendientes, pero no en los módulos padre ni en los hermanos.
