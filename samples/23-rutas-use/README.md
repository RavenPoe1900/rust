# 23 · Rutas y use

> Rust Book: capítulos 7.3 y 7.4 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p rutas-use` · Tests: `cargo test -p rutas-use`

<!-- nav -->
[← 22 · Módulos y visibilidad](../22-modulos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [24 · Módulos en archivos, campos privados y dependencias →](../24-modulos-archivos-dependencias/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es una **ruta** (`geometria::formas::area_circulo`);
- rutas relativas y absolutas, y las palabras `crate`, `super` y `self`;
- cómo usar **`use`** para no escribir rutas largas, y `as` para cambiar el nombre;
- qué significa `pub(crate)`.

Conviene haber leído la [lección 22](../22-modulos/README.md) (módulos y `pub`).

---

## Conceptos desde cero

### 1. Rutas: la dirección de las cosas

Una **ruta** (*path*) es el camino para llegar a algo, con los nombres separados por `::`. Funciona como las rutas de archivos de tu ordenador:

| Ruta Rust | Parecido en carpetas | Significado |
|---|---|---|
| `crate::tienda::precios` | `/tienda/precios` | **absoluta**: empieza desde la raíz del crate |
| `tienda::precios` | `tienda/precios` | **relativa**: empieza desde donde estás |
| `super::sal` | `../sal` | sube al módulo padre |
| `self::sal` | `./sal` | en el módulo actual |

Ejemplo con `super`: una receta (submódulo) usa la sal que está en la cocina (módulo padre):

```rust
mod cocina {
    pub fn sal() -> &'static str {
        "sal"
    }

    pub mod recetas {
        pub fn sopa() -> String {
            format!("agua + {}", super::sal())   // super = cocina
        }
    }
}

fn main() {
    println!("{}", cocina::recetas::sopa());
}
```

```text
agua + sal
```

Las rutas también sirven para la librería estándar de Rust (`std`) y para crates externos: `std::collections::HashMap` es "el tipo `HashMap`, dentro del módulo `collections`, dentro del crate `std`".

**Error típico: olvidar la ruta.** Si escribes solo el nombre, Rust lo busca en el módulo actual y no lo encuentra:

```rust
mod matematicas {
    pub fn doble(x: i32) -> i32 { x * 2 }
}

fn main() {
    println!("{}", doble(4));
}
```

```text
error[E0425]: cannot find function `doble` in this scope
 --> src/main.rs:6:20
  |
6 |     println!("{}", doble(4));
  |                    ^^^^^ not found in this scope
  |
help: consider importing this function
  |
1 + use crate::matematicas::doble;
  |
```

El compilador propone la solución: escribir `matematicas::doble(4)` o usar `use`, que es lo siguiente.

### 2. `use`: atajos para no repetir rutas

Escribir `tienda::precios::con_iva` cada vez es largo. **`use`** crea un atajo: a partir de esa línea, el nombre corto funciona.

```rust
mod mates {
    pub fn doble(x: i32) -> i32 { x * 2 }
    pub fn triple(x: i32) -> i32 { x * 3 }
}

use mates::doble;               // un elemento
use mates::{doble as d, triple}; // varios a la vez; `as` pone un alias

fn main() {
    println!("{} {} {}", doble(4), d(5), triple(2));
}
```

```text
8 10 6
```

- `use mates::doble;` → ahora `doble` significa `mates::doble`.
- `use mates::{a, b};` → varios de una vez, entre llaves.
- `as` → con otro nombre. Útil si dos módulos tienen algo con el mismo nombre.

**Con la librería estándar** se usa todo el rato:

```rust
use std::collections::HashMap;

fn main() {
    let mut edades = HashMap::new();
    edades.insert("Ana", 30);
    println!("{:?}", edades);
}
```

```text
{"Ana": 30}
```

**`use` no copia ni carga nada.** Solo crea un nombre corto para algo que ya existe. Es el equivalente a `import { x } from '...'` de JS, pero sin ejecutar ningún archivo.

**`use super::*;`** trae *todo* lo del módulo padre. Lo verás en todos los tests: `mod tests { use super::*; ... }` permite a los tests usar las funciones del archivo sin escribir rutas.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p rutas-use` y compara lo que sale con el código:

```text
── básico ──
relativa: 3.141592653589793
absoluta: 3.141592653589793
── intermedio ──
con super: 12.57
constante: 100
── avanzado ──
área = 12.566370614359172, redondeada = 12.57
redondeada directa = 12.57
stock de teclado: Some(3)
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | La misma función con ruta relativa y con ruta absoluta (`crate::`) |
| 🟡 Intermedio | `mod geometria`, `intermedio()` | `super::` para usar algo del módulo padre, y una constante `pub(crate)` |
| 🔴 Avanzado | líneas `use`, `avanzado()` | `use` con `{ }`, `as` y un `use` de la librería estándar (`HashMap`) |

`std::f64::consts::PI` es una ruta a la constante π de la librería estándar: también usa `::`. `(x * 100.0).round() / 100.0` redondea a 2 decimales: multiplica, redondea al entero más cercano y vuelve a dividir. `HashMap` se explica en la [lección 20](../20-colecciones/README.md); aquí solo sirve para ver un `use` de la librería estándar.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0425: cannot find function ... in this scope` | Llamar sin la ruta y sin `use` | Escribir la ruta completa o añadir `use` |
| `E0432: unresolved import` | La ruta del `use` está mal escrita o le falta un nivel | Revisar la ruta desde la raíz (`crate::...`) |
| `E0252: the name ... is defined multiple times` | Dos `use` traen dos cosas con el mismo nombre | Renombrar una con `as` |

## Resumen

- **Rutas** con `::`: `crate::` (desde la raíz), `super::` (el padre), `self::` (el actual).
- **`use`** crea atajos para no repetir rutas; `{ }` trae varias cosas y `as` les cambia el nombre.
- `pub(crate)` hace algo visible en todo el crate, pero no para quien lo use como librería.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Ruta (path)](../../glosario/23-rutas-use/ruta-path.md) · [`use`](../../glosario/23-rutas-use/use.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 22 · Módulos y visibilidad](../22-modulos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [24 · Módulos en archivos, campos privados y dependencias →](../24-modulos-archivos-dependencias/README.md)
<!-- /nav -->
