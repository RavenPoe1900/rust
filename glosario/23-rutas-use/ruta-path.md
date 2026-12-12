# Ruta (path)

> Lección [23 · Rutas y use](../../samples/23-rutas-use/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **ruta** (*path*) es la dirección de un elemento: los nombres de los módulos separados por `::`, como las carpetas de un archivo separadas por `/`.

```rust
tienda::precios::con_iva(100.0)   // dentro de tienda, dentro de precios, la función con_iva
```

Palabras especiales al principio de una ruta:

- `crate::` → desde la raíz de tu crate (como `/` en carpetas);
- `super::` → desde el módulo padre (como `../`);
- `self::` → desde el módulo actual (como `./`).

Las rutas también llevan a la librería estándar (`std::fs::read_to_string`) y a crates externos (`serde::Serialize`).

## Ejemplos

```rust
crate::inventario::Producto   // desde la raíz
super::utilidades::formatear  // desde el módulo padre
self::interno::calcular       // desde el módulo actual
std::fs::read_to_string       // desde otro crate
```

## Para profundizar

Una ruta (*path*) identifica un elemento mediante segmentos separados por `::`. Puede ser **absoluta**, desde la raíz del crate (`crate::...`) o desde un crate externo (`serde::...`), o **relativa** (`self::...`, `super::...` o un nombre visible en el ámbito actual).

- **Segmentos especiales**: `crate` (raíz del crate actual), `self` (módulo actual), `super` (módulo padre) y `Self` (el tipo implementado).
- **Sintaxis totalmente cualificada**: `<Tipo as Trait>::metodo` resuelve ambigüedades cuando dos traits definen el mismo método.
- **Genéricos en rutas**: el *turbofish* `Vec::<u8>::new()` o `iter.collect::<Vec<_>>()`.
- **Crates externos**: en la edición 2018 y posteriores basta con declararlos en `Cargo.toml`; ya no se necesita `extern crate`.
