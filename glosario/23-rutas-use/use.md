# `use`

> Lección [23 · Rutas y use](../../samples/23-rutas-use/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`use` crea un **atajo** para no escribir una ruta larga cada vez:

```rust
use std::collections::HashMap;

let mapa: HashMap<&str, i32> = HashMap::new();   // en vez de std::collections::HashMap::new()
```

No copia ni carga nada: solo da un nombre corto a algo que ya existe. Formas habituales:

- varios a la vez: `use std::io::{Read, Write};`
- con otro nombre: `use mates::doble as d;`
- todo lo del módulo padre: `use super::*;` (lo verás en todos los tests)

Es el `import` de JS.

## Ejemplos

```rust
use std::collections::HashMap;
use std::io::{self, Read};          // varios a la vez
use crate::inventario::Producto as P; // con alias

let m: HashMap<String, P> = HashMap::new();
```

## Para profundizar

`use` crea un enlace local (un alias) a una ruta, para referirse a un elemento por un nombre corto. Solo afecta a la resolución de nombres al compilar; no carga ni ejecuta nada.

- **Formas**: elementos agrupados (`use std::io::{self, Read, Write};`), renombrado (`use std::fmt::Result as FmtResult;`) y *glob* (`use super::*;`, habitual en tests y *preludes*).
- **Convención**: importar el módulo padre en el caso de funciones (`use std::fs; fs::read(...)`) y el elemento en el caso de tipos y traits (`use std::collections::HashMap;`).
- **Traits**: para llamar a los métodos de un trait, este debe estar en ámbito; por eso existen los *preludes* (`use loco_rs::prelude::*;`).
- **`pub use`**: además de importar, re-exporta el elemento.
