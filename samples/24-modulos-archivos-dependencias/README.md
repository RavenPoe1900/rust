# 24 · Módulos en archivos, campos privados y dependencias

> Rust Book: capítulos 7.5 y 14 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p modulos-archivos` · Tests: `cargo test -p modulos-archivos`

<!-- nav -->
[← 23 · Rutas y use](../23-rutas-use/README.md) · [Índice](../../README.md#hoja-de-ruta) · [25 · Traits →](../25-traits/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- cómo poner un módulo en **su propio archivo** con `mod nombre;`;
- cómo usar **campos privados** para que nadie pueda crear datos inválidos;
- qué es `pub use` (exponer algo desde otro sitio);
- qué es un **crate externo** (dependencia) y cómo se añade.

Conviene haber leído las lecciones [22](../22-modulos/README.md) y [23](../23-rutas-use/README.md).

---

## Conceptos desde cero

### 1. Módulos en archivos separados

Los módulos con llaves sirven para ejemplos, pero en un proyecto real cada módulo suele ir **en su propio archivo**. Se hace en dos pasos:

**1.** Creas el archivo `src/contador.rs` con el contenido, **sin** `mod` ni llaves:

```rust
// src/contador.rs
pub fn sumar() {
    println!("sumando...");
}

pub fn total() -> u32 {
    42
}
```

**2.** En `main.rs` lo declaras con `mod` y **punto y coma** en lugar de llaves:

```rust
// src/main.rs
mod contador;   // ← "existe un módulo contador: búscalo en contador.rs"

fn main() {
    contador::sumar();
    println!("{}", contador::total());
}
```

```text
sumando...
42
```

`mod contador;` es exactamente lo mismo que `mod contador { ...contenido de contador.rs... }`. El nombre del archivo es el nombre del módulo.

**Esto es muy distinto de JS.** En JS cada archivo es automáticamente un módulo. En Rust, **un archivo que nadie declara con `mod` no existe para el compilador**. Si creas `src/olvidado.rs` con texto que ni siquiera es Rust, el programa compila sin problema, porque nadie escribió `mod olvidado;`. En cuanto se añade esa línea, falla:

```text
error: expected one of `!` or `::`, found `no`
 --> src/olvidado.rs:1:6
  |
1 | esto no es Rust !!!
  |      ^^ expected one of `!` or `::`
```

**Error típico: el archivo no existe** (o tiene otro nombre):

```text
error[E0583]: file not found for module `inventario`
 --> src/main.rs:1:1
  |
1 | mod inventario;
  | ^^^^^^^^^^^^^^^
  |
  = help: to create the module `inventario`, create file "src/inventario.rs" or "src/inventario/mod.rs"
```

**Submódulos en carpetas.** Si `inventario` tiene a su vez un submódulo `auditoria`, va en una carpeta con el nombre del módulo:

```text
src/
├── main.rs            mod inventario;
├── inventario.rs      mod auditoria;
└── inventario/
    └── auditoria.rs
```

(También existe el estilo antiguo `src/inventario/mod.rs` en lugar de `src/inventario.rs`. Funcionan igual; lo verás en proyectos viejos.)

### 2. Campos privados: datos que siempre son válidos

`pub` también se aplica a los **campos de un struct**, uno por uno. Un struct puede ser público y tener campos privados:

```rust
mod banco {
    pub struct Cuenta {
        pub titular: String,   // se puede leer y cambiar desde fuera
        saldo: u32,            // privado: solo el módulo banco lo toca
    }

    impl Cuenta {
        pub fn new(titular: &str) -> Cuenta {
            Cuenta { titular: titular.to_string(), saldo: 0 }
        }

        pub fn saldo(&self) -> u32 {   // "getter": leer sí, escribir no
            self.saldo
        }

        pub fn depositar(&mut self, cantidad: u32) {
            self.saldo += cantidad;
        }
    }
}

fn main() {
    let mut c = banco::Cuenta::new("Luis");
    c.depositar(50);
    println!("{} tiene {}", c.titular, c.saldo());
}
```

```text
Luis tiene 50
```

Desde fuera del módulo **no se puede leer el campo directamente**:

```rust
println!("{}", c.saldo);   // ❌ el campo, no el método
```

```text
error[E0616]: field `saldo` of struct `Cuenta` is private
```

**Ni crear el struct a mano**, porque habría que dar valor a un campo privado:

```rust
let c = banco::Cuenta { titular: "Luis".into(), saldo: 1_000_000 };   // ❌
```

```text
error[E0451]: field `saldo` of struct `Cuenta` is private
```

**Para qué sirve.** Si `saldo` fuera `pub`, cualquier parte del programa podría escribir `c.saldo = 1_000_000`. Al hacerlo privado, la **única** forma de cambiarlo es a través de los métodos del módulo (`new`, `depositar`), y esos métodos pueden comprobar las reglas. Es como un cajero automático: no metes la mano en la caja fuerte, usas los botones, y los botones hacen las comprobaciones.

En el código de la lección, `Producto::new` devuelve `None` si el nombre está vacío. Como los campos son privados, **es imposible** que exista un `Producto` sin nombre en todo el programa.

### 3. `pub use`: mostrar algo desde otra dirección

`pub use` hace dos cosas a la vez: crea el atajo (como `use`) **y** lo hace público. Sirve para que otros usen una ruta corta aunque el código esté en un sitio más profundo:

```rust
mod motor {
    pub mod partes {
        pub struct Rueda;
    }
}

pub use motor::partes::Rueda;   // Rueda también está ahora en la raíz

fn main() {
    let _r = Rueda;                          // ruta corta
    let _r2 = crate::motor::partes::Rueda;   // la ruta larga sigue funcionando
}
```

Las librerías lo usan para que puedas escribir `use loco_rs::prelude::*;` y tener todo a mano sin conocer cómo están organizadas por dentro. Si vienes de TS, es el `index.ts` que re-exporta cosas de otros archivos.

### 4. Crates externos (dependencias)

Para usar un crate de otra persona, se añade en el `Cargo.toml` de tu proyecto:

```toml
[dependencies]
serde = "1"
```

y después se usa con rutas, como si fuera un módulo más:

```rust
use serde::Serialize;
```

El `"1"` significa "cualquier versión 1.x.y". El archivo `Cargo.lock` guarda la versión exacta que se descargó, para que todo el mundo compile con la misma. Lo verás en la [lección 33](../33-cli/README.md).

---

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p modulos-archivos` y compara lo que sale con el código:

```text
── básico ──
teclado → stock 3
── intermedio ──
nombre vacío → None
  [auditoría] vendidos 1 de mouse
vender 1 → Ok(())
vender 1 más → Err("stock insuficiente de mouse")
── avanzado ──
  [auditoría] vendidos 2 de teclado
Ok(())
stock final: 1
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `mod inventario;`, [src/inventario.rs](src/inventario.rs), `basico()` | Un módulo en su propio archivo y `pub use` |
| 🟡 Intermedio | `Producto::new`, `vender`, `intermedio()` | Campos privados: solo se crea con el constructor y solo se cambia con métodos |
| 🔴 Avanzado | submódulo `auditoria` en `inventario.rs`, `avanzado()` | Un submódulo privado con una función `pub(super)` |

**Del código:**
- En `inventario.rs`, el submódulo `auditoria` es privado y su función es `pub(super)`: solo `inventario` puede llamarla. Desde `main` no se ve.
- Las líneas que empiezan con `//!` son comentarios de documentación del módulo entero (los de `///` documentan lo que viene debajo).
- `Option`, `Some` y `None` (en `Producto::new`) y `Result`, `Ok` y `Err` (en `vender`) se explican en las lecciones [19](../19-enums/README.md) y [21](../21-errores/README.md).
- `mod tests` puede probar funciones privadas de **su propio** módulo porque es un **hijo** de él, y lo privado es visible para los hijos.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0583: file not found for module` | `mod x;` sin archivo `x.rs` (o con otro nombre) | Crear `src/x.rs` o corregir el nombre |
| `E0616: field ... is private` | Leer o cambiar un campo privado desde fuera | Usar un método (getter o `vender`) |
| `E0451: field ... is private` | Crear un struct con campos privados desde fuera | Usar el constructor (`new`) |
| Un archivo `.rs` "no hace nada" | Nadie lo declara con `mod` | Añadir `mod nombre;` en su módulo padre |

## Cómo funciona Rust por dentro

**El compilador trabaja con el crate entero.** `rustc` parte de `main.rs` (o `lib.rs`), sigue cada `mod` para encontrar los demás archivos y construye un único árbol de módulos. Después compila todo junto. Por eso un archivo que no está en el árbol se ignora.

**Dependencias.** Al añadir un crate externo (`cargo add serde`), Cargo lo descarga de crates.io, lo compila una vez y lo guarda. Desde tu código se usa como un módulo más (`use serde::Serialize;`). Lo verás en la práctica en la [lección 33](../33-cli/README.md).

## Resumen

- `mod nombre;` (con `;`) carga el módulo de `nombre.rs`; un archivo sin `mod` que lo declare no se compila.
- **Campos privados** + constructor `new` = datos que siempre cumplen las reglas.
- `pub use` expone algo desde otra dirección, más corta o más cómoda.
- Un **crate externo** se añade con `cargo add` y se usa con `use`, como cualquier módulo.

---

<!-- nav -->
[← 23 · Rutas y use](../23-rutas-use/README.md) · [Índice](../../README.md#hoja-de-ruta) · [25 · Traits →](../25-traits/README.md)
<!-- /nav -->
