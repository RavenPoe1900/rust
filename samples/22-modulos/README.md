# 22 · Módulos y visibilidad

> Rust Book: capítulos 7.1 y 7.2 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p modulos` · Tests: `cargo test -p modulos`

<!-- nav -->
[← 21 · Manejo de errores](../21-errores/README.md) · [Índice](../../README.md#hoja-de-ruta) · [23 · Rutas y use →](../23-rutas-use/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué problema resuelven los módulos;
- qué es un **crate** y qué es un **módulo**;
- cómo crear módulos con `mod` en el mismo archivo;
- por qué en Rust **todo es privado** por defecto y cómo hacerlo público con `pub`;
- cómo anidar módulos dentro de módulos.

Conviene haber leído las lecciones [02](../02-funciones/README.md) (funciones) y [18](../18-structs/README.md) (structs, `impl`, métodos).

---

## Conceptos desde cero

### 1. El problema: un solo archivo enorme

Hasta ahora todo el código de cada lección estaba en `main.rs`. Con un programa pequeño no pasa nada, pero imagina una tienda online real: usuarios, productos, pedidos, pagos, envíos... Si todo está en un archivo de 10.000 líneas:

- cuesta encontrar las cosas;
- dos funciones distintas no pueden llamarse igual (`crear` para usuarios y `crear` para productos);
- cualquier parte del código puede tocar cualquier dato, aunque no debería.

Los **módulos** resuelven estos tres problemas. Piensa en un armario: en vez de tirar toda la ropa en un montón, la pones en **cajones** con etiqueta ("camisetas", "calcetines"). Un módulo es un cajón con nombre donde guardas funciones, structs y otros elementos relacionados.

### 2. Crate: tu programa completo

Un **crate** es la unidad que compila Rust: **un programa entero o una librería entera**.

- Si tiene `src/main.rs`, es un **crate binario**: se convierte en un ejecutable.
- Si tiene `src/lib.rs`, es un **crate de librería**: código para que lo usen otros crates.

Las dependencias que descargas de internet (de [crates.io](https://crates.io)) también son crates. `serde`, `tokio` o `axum`, que verás más adelante, son crates escritos por otras personas. Es lo mismo que un paquete de npm.

Cada lección de este curso es un crate (`modulos`, `errores`...). Por eso se ejecuta con `cargo run -p modulos`: `-p` significa *package*, el paquete que contiene el crate.

Siguiendo con la comparación: el **crate es el armario** y los **módulos son los cajones**.

### 3. Tu primer módulo: `mod`

Un módulo se crea con la palabra `mod`, un nombre y unas llaves con el contenido:

```rust
mod saludos {
    pub fn hola(nombre: &str) {
        println!("Hola, {nombre}");
    }

    pub fn adios(nombre: &str) {
        println!("Adiós, {nombre}");
    }
}

fn main() {
    saludos::hola("Ana");
    saludos::adios("Ana");
}
```

```text
Hola, Ana
Adiós, Ana
```

- `mod saludos { ... }` crea un cajón llamado `saludos`.
- Para llamar a una función de dentro se escribe **`módulo::función`**: `saludos::hola`. El `::` es como la `/` de una carpeta: "dentro de `saludos`, la función `hola`".
- La palabra `pub` delante de `fn` es obligatoria aquí. La sección siguiente explica por qué.

**Nombres repetidos sin problema.** Dos módulos pueden tener una función con el mismo nombre, porque el módulo forma parte del nombre completo:

```rust
mod usuarios {
    pub fn crear() { println!("usuario creado"); }
}

mod productos {
    pub fn crear() { println!("producto creado"); }
}

fn main() {
    usuarios::crear();
    productos::crear();
}
```

```text
usuario creado
producto creado
```

A esto se le llama **espacio de nombres** (*namespace*): cada módulo tiene sus propios nombres y no chocan con los de otro.

### 4. Privado por defecto, `pub` para compartir

En Rust **todo lo que hay dentro de un módulo es privado** salvo que lleve `pub` (de *public*). "Privado" significa que solo se puede usar **desde dentro** del propio módulo.

```rust
mod saludos {
    pub fn hola() { println!("hola"); }
    fn secreto() { println!("secreto"); }   // sin pub: privada
}

fn main() {
    saludos::hola();      // ✅ es pub
    saludos::secreto();   // ❌ es privada
}
```

```text
error[E0603]: function `secreto` is private
 --> src/main.rs:8:14
  |
8 |     saludos::secreto();
  |              ^^^^^^^ private function
```

**Pero desde dentro del módulo sí se puede usar.** Lo privado no está prohibido, solo es "de uso interno":

```rust
mod saludos {
    fn secreto() -> &'static str {
        "privado"
    }

    pub fn usa_secreto() -> String {
        format!("el secreto es '{}'", secreto())   // ✅ misma casa
    }
}

fn main() {
    println!("{}", saludos::usa_secreto());
}
```

```text
el secreto es 'privado'
```

**Para qué sirve.** Es como un restaurante: la carta (lo `pub`) es lo que el cliente puede pedir; la cocina (lo privado) es cómo se prepara, y el cliente no entra en ella. Así puedes cambiar cómo funciona la cocina sin romper nada fuera, porque nadie de fuera depende de ella.

| Escribes | Quién puede usarlo |
|---|---|
| nada (por defecto) | solo el propio módulo y los módulos que tiene dentro |
| `pub` | cualquiera que pueda llegar al módulo |
| `pub(crate)` | todo tu crate, pero no otros crates que lo usen como librería |
| `pub(super)` | el módulo padre (el que lo contiene) |

Si vienes de JS/TS: `pub` es el equivalente a `export`. La diferencia es que en TS las cosas sin `export` son privadas **del archivo**; en Rust son privadas **del módulo**.

### 5. Módulos dentro de módulos

Un módulo puede contener otros módulos, igual que una carpeta contiene subcarpetas:

```rust
mod tienda {
    pub mod precios {
        pub fn con_iva(precio: f64) -> f64 {
            precio * 1.21
        }
    }

    pub mod descuentos {
        pub fn rebajar(precio: f64, porcentaje: f64) -> f64 {
            precio - precio * porcentaje / 100.0
        }
    }
}

fn main() {
    println!("{}", tienda::precios::con_iva(100.0));
    println!("{}", tienda::descuentos::rebajar(100.0, 20.0));
}
```

```text
121
80
```

El árbol queda así:

```text
crate                  ← la raíz (main.rs)
├── main
└── tienda
    ├── precios
    │   └── con_iva
    └── descuentos
        └── rebajar
```

**Hay que poner `pub` en cada nivel.** Para llegar a `con_iva` desde `main` tienen que ser públicos `precios` **y** `con_iva`. Si el submódulo es privado, la función no se ve aunque sea `pub`, como un cajón cerrado con llave aunque lo de dentro esté a la vista:

```rust
mod a {
    mod b {                 // sin pub
        pub fn f() {}
    }
}

fn main() {
    a::b::f();
}
```

```text
error[E0603]: module `b` is private
 --> src/main.rs:8:8
  |
8 |     a::b::f();
  |        ^  - function `f` is not publicly re-exported
  |        |
  |        private module
```

(`tienda` no necesita `pub` porque `main` está en el mismo nivel que `tienda`: los dos están en la raíz.)

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p modulos` y compara lo que sale con el código:

```text
── básico ──
Hola, Ana
Adiós, Ana
── intermedio ──
transferir 100 cuesta 102
── avanzado ──
cobrados 30 €
¿hay stock de 0 unidades? false
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `mod saludos`, `basico()` | Un módulo en línea y cómo llamar a sus funciones con `saludos::hola` |
| 🟡 Intermedio | `mod banco`, `intermedio()` | Una constante y una función privadas usadas por una función pública |
| 🔴 Avanzado | `mod tienda`, `avanzado()` | Módulos anidados con `pub` en cada nivel |

La línea comentada con `// ❌` en `intermedio()` es el error que verías al llamar a una función privada. Lee también el comentario del test `lo_publico_usa_lo_privado`: explica por qué el módulo `tests` no puede ver lo privado de `banco`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0603: function ... is private` | Falta `pub` en la función | Añadir `pub` si debe usarse desde fuera |
| `E0603: module ... is private` | Falta `pub` en un módulo intermedio de la ruta | Poner `pub mod` en cada nivel |
| `E0425: cannot find function ... in this scope` | Llamar sin la ruta | Escribir `modulo::funcion` (o usar `use`, [lección 23](../23-rutas-use/README.md)) |

## Si vienes de JS/NestJS

| TS | Rust |
|---|---|
| `export` | `pub` |
| cada archivo es un módulo | un archivo solo es módulo si alguien escribe `mod nombre;` |
| `import { x } from './a'` | `mod a;` (declara el módulo) + `use a::x;` (atajo) |
| `index.ts` que re-exporta | `pub use` |
| `private` en una clase | campo sin `pub` (privado del **módulo**, no de la clase) |
| paquete de npm | crate de crates.io |

## Cómo funciona Rust por dentro

**Los módulos no existen al ejecutar.** Son solo una forma de organizar nombres para el compilador. En el ejecutable final, `saludos::hola` es una función más; organizar en módulos no tiene ningún coste de velocidad.

**La privacidad se comprueba al compilar.** No hay ninguna comprobación mientras el programa corre: si algo privado se usa desde fuera, el programa directamente no compila.

**Privacidad por módulo, no por tipo.** Lo privado es visible en el módulo donde se declara **y en sus hijos**, pero no en el padre ni en los hermanos.

## Resumen

- **Crate** = un programa o librería completo (el armario). **Módulo** = un grupo con nombre dentro del crate (un cajón).
- `mod nombre { ... }` crea un módulo en el mismo archivo; sus cosas se usan con `nombre::cosa`.
- **Todo es privado** por defecto; `pub` lo hace público. Hace falta `pub` en cada nivel de la ruta.
- Lo privado se ve en su módulo y en sus hijos; no en el padre ni en los hermanos.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Módulo](../../glosario/22-modulos/modulo.md) · [Visibilidad (`pub`)](../../glosario/22-modulos/visibilidad-pub.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 21 · Manejo de errores](../21-errores/README.md) · [Índice](../../README.md#hoja-de-ruta) · [23 · Rutas y use →](../23-rutas-use/README.md)
<!-- /nav -->
