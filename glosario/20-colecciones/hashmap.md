# HashMap

> Lección [20 · Colecciones: Vec, String, HashMap](../../samples/20-colecciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **`HashMap`** guarda **pares clave → valor** y permite encontrar un valor muy rápido a partir de su clave, como un diccionario: buscas la palabra y encuentras su definición. Es el equivalente al `Map` de JavaScript.

```rust
use std::collections::HashMap;
let mut stock = HashMap::new();
stock.insert("manzana", 5);
let n = stock.get("manzana");   // Some(5); None si no existe
```

Las claves son únicas (insertar una existente sustituye su valor) y **no guarda ningún orden**. Si necesitas orden, usa `BTreeMap`.

## Ejemplos

```rust
use std::collections::HashMap;

let mut stock: HashMap<String, u32> = HashMap::new();
stock.insert("manzana".into(), 10);
stock.insert("pera".into(), 4);

if let Some(n) = stock.get("manzana") { println!("{n} manzanas"); }
```

## Para profundizar

`HashMap<K, V>` es una tabla hash que asocia claves únicas con valores, con búsqueda, inserción y borrado en O(1) en promedio. La implementación estándar se basa en SwissTable (crate `hashbrown`).

- **Requisitos de la clave**: `K: Eq + Hash`. Por eso `f64` no sirve directamente como clave (no implementa `Eq`).
- **Hasher**: por defecto SipHash 1-3 con semilla aleatoria, resistente a ataques de colisión (*HashDoS*), pero no el más rápido. Para claves internas y confiables se pueden usar hashers más rápidos como `ahash` o `FxHash`.
- **Orden**: la iteración no tiene un orden definido. Si se necesita, se usa `BTreeMap` (ordenado por clave, O(log n)) o el crate `indexmap` (orden de inserción).
- **Préstamos**: `get` acepta formas prestadas de la clave (`&str` para claves `String`) gracias al trait `Borrow`.
