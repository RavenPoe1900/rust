# 09 · Variables, mut y const

> Rust Book: capítulo 3.1 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p variables` · Tests: `cargo test -p variables`

<!-- nav -->
[← 08 · Cargo y tests](../08-cargo-y-tests/README.md) · [Índice](../../README.md#hoja-de-ruta) · [10 · Tipos básicos: enteros, decimales, bool y char →](../10-tipos-basicos/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- por qué en Rust las variables **no se pueden cambiar** si no lo pides, y cómo pedirlo (`mut`);
- los operadores que cambian una variable: `+=`, `-=`, `*=`...;
- qué es una **constante** (`const`) y en qué se diferencia de una variable.

Conviene haber leído la [lección 01](../01-hola-mundo/README.md) (variables con `let`) y la [02](../02-funciones/README.md) (funciones).

---

## Conceptos desde cero

### 1. Repaso: qué es una variable

Una **variable** es un nombre que apunta a un valor guardado en memoria. Se crea con `let`:

```rust
let edad = 30;
println!("{edad}");
```

```text
30
```

En la lección 01 solo creábamos variables y las leíamos. Ahora veremos qué pasa cuando quieres **cambiar** su valor.

### 2. Inmutable por defecto

**Inmutable** significa "que no se puede cambiar". En Rust, una variable creada con `let` es inmutable: una vez le das un valor, ese valor es fijo.

```rust
fn main() {
    let x = 5;
    x = 6; // intento de cambiarla
    println!("{x}");
}
```

```text
error[E0384]: cannot assign twice to immutable variable `x`
  |
1 |     let x = 5;
  |         - first assignment to `x`
2 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
1 |     let mut x = 5;
  |         +++
```

El mensaje dice: "no se puede asignar dos veces a una variable inmutable", y propone la solución: añadir `mut`.

**¿Por qué Rust lo hace así?** Porque la mayoría de los valores no necesitan cambiar, y saber que algo **no** cambia hace el código más fácil de entender: si ves `let total = 100;` al principio de una función, sabes que vale 100 en toda la función, sin tener que buscar si alguien lo modificó más abajo. Muchos errores de programación vienen de valores que alguien cambió sin que te dieras cuenta.

Si vienes de JavaScript: el `let` de Rust se comporta como el `const` de JS.

### 3. Variables mutables: `mut`

**Mutable** significa "que se puede cambiar". Para que una variable lo sea, se escribe `mut` después de `let`:

```rust
fn main() {
    let mut puntos = 0;
    println!("{puntos}");
    puntos = 10;          // cambiar el valor
    println!("{puntos}");
    puntos += 5;          // sumarle 5 (equivale a: puntos = puntos + 5)
    println!("{puntos}");
}
```

```text
0
10
15
```

Los operadores para modificar una variable a partir de su propio valor:

| Operador | Equivale a | Ejemplo con `x = 10` | Resultado |
|---|---|---|---|
| `x += 3` | `x = x + 3` | suma | `13` |
| `x -= 3` | `x = x - 3` | resta | `7` |
| `x *= 2` | `x = x * 2` | multiplica | `20` |
| `x /= 2` | `x = x / 2` | divide | `5` |

```rust
let mut x = 10;
x -= 3;  println!("{x}");  // 7
x *= 2;  println!("{x}");  // 14
x /= 7;  println!("{x}");  // 2
```

**Ojo:** `mut` permite cambiar el **valor**, pero no el **tipo**. Si una variable guarda un número, no puede pasar a guardar un texto:

```rust
let mut x = 5;
x = "hola";
```

```text
error[E0308]: mismatched types
  |
1 |     let mut x = 5;
  |                 - expected due to this value
2 |     x = "hola";
  |         ^^^^^^ expected integer, found `&str`
```

### 4. Constantes: `const`

Una **constante** es un valor fijo que **nunca** cambia y que se conoce antes de ejecutar el programa: el número de segundos de una hora, un porcentaje de impuesto, un límite máximo.

```rust
const IVA: f64 = 0.21;
const SEGUNDOS_POR_HORA: u32 = 60 * 60;

fn main() {
    println!("{IVA} {SEGUNDOS_POR_HORA}");
}
```

```text
0.21 3600
```

En qué se diferencia de una variable con `let`:

| | `let` | `const` |
|---|---|---|
| ¿Se puede cambiar? | Solo con `mut` | Nunca |
| ¿Hay que escribir el tipo? | No, Rust lo deduce | **Sí, siempre** |
| ¿Dónde se puede declarar? | Dentro de funciones | En cualquier sitio, también fuera de funciones |
| ¿Cuándo se calcula su valor? | Al ejecutar el programa | Al compilar |
| Nombre | `minusculas_con_guiones` | `MAYUSCULAS_CON_GUIONES` |

Si olvidas el tipo:

```rust
const MAX = 10;
```

```text
error: missing type for `const` item
  |
1 | const MAX = 10;
  |          ^ help: provide a type for the constant: `: i32`
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p variables` y compara lo que sale con el código:

```text
── básico ──
x = 5
── intermedio ──
contador = 0
contador = 2
saldo = 140
── avanzado ──
Una hora tiene 3600 segundos
3 horas = 10800 segundos
100 € con IVA = 121.00 €
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Una variable inmutable, y el error que da cambiarla (comentado) |
| 🟡 Intermedio | `intermedio()` | Variables `mut` que se van cambiando con `+=`, `-=` y `*=` |
| 🔴 Avanzado | `precio_con_iva()`, `horas_a_segundos()`, `avanzado()` | Constantes declaradas fuera de las funciones y usadas en varias |

Las líneas con `// ❌` muestran el error que verías: quita el `//` del principio para comprobarlo. Las constantes `SEGUNDOS_POR_HORA` e `IVA` están **fuera** de las funciones, al principio del archivo, para que cualquier función pueda usarlas.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `cannot assign twice to immutable variable` | Cambiar una variable sin `mut` | `let mut x = ...` |
| `mismatched types: expected integer, found &str` al asignar | Meter un valor de otro tipo en una variable `mut` | Usar shadowing (`let x = ...`, [lección 12](../12-shadowing-overflow-conversiones/README.md)) si de verdad quieres otro tipo |
| `missing type for const item` | `const` sin tipo | `const MAX: u32 = 10;` |

## Cómo funciona Rust por dentro

**Por qué inmutable por defecto.** Si el compilador sabe que un valor no cambia, puede optimizar mejor y, sobre todo, puede garantizar que nadie lo modifica a tus espaldas. Esto será la base de las reglas de seguridad de las lecciones [16](../16-ownership/README.md) y [17](../17-borrowing/README.md), y de la programación con varios hilos ([lección 36](../36-concurrencia/README.md)). Cambiar algo es posible, pero tiene que quedar **visible** (`mut`).

**Constantes.** Una `const` no ocupa una variable en ejecución: el compilador **pega su valor** en cada sitio donde se usa. Por eso su valor tiene que conocerse al compilar (`60 * 60` vale; el resultado de leer un archivo, no).

## Resumen

- `let` crea variables **inmutables**; `let mut`, variables que se pueden cambiar (pero no de tipo).
- `+=`, `-=`, `*=` y `/=` cambian una variable `mut` usando su valor anterior.
- `const` es un valor fijo, con tipo obligatorio y nombre en MAYÚSCULAS; puede ir fuera de las funciones.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Constante (`const`)](../../glosario/09-variables/constante-const.md) · [Inmutable](../../glosario/09-variables/inmutable.md) · [Mutable (`mut`)](../../glosario/09-variables/mutable-mut.md) · [Variable](../../glosario/09-variables/variable.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 08 · Cargo y tests](../08-cargo-y-tests/README.md) · [Índice](../../README.md#hoja-de-ruta) · [10 · Tipos básicos: enteros, decimales, bool y char →](../10-tipos-basicos/README.md)
<!-- /nav -->
