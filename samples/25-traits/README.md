# 25 · Traits

> Rust Book: capítulo 10.2 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p traits` · Tests: `cargo test -p traits`

<!-- nav -->
[← 24 · Módulos en archivos, campos privados y dependencias](../24-modulos-archivos-dependencias/README.md) · [Índice](../../README.md#hoja-de-ruta) · [26 · Genéricos →](../26-genericos/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es un **trait** y cómo definir uno con métodos obligatorios y **métodos por defecto**;
- cómo implementar un trait para tus tipos y para tipos que no son tuyos (`u32`);
- cómo escribir funciones que aceptan **cualquier tipo que cumpla un trait** (`&impl Trait`);
- qué significa devolver `impl Trait`.

Conviene haber leído las lecciones [18](../18-structs/README.md) (structs e `impl`) y [21, sección 8](../21-errores/README.md) (qué es un trait).

---

## Conceptos desde cero

### 1. Repaso: qué es un trait

Un **trait** es un **contrato**: una lista de métodos que un tipo se compromete a tener. En la lección 21 lo comparamos con una certificación: "todo tipo con el trait `Sonido` sabe hacer `hacer_sonido()`".

```rust
trait Sonido {
    fn hacer_sonido(&self) -> String;   // solo la firma: sin cuerpo
}

struct Perro;
struct Gato;

impl Sonido for Perro {
    fn hacer_sonido(&self) -> String {
        String::from("¡Guau!")
    }
}

impl Sonido for Gato {
    fn hacer_sonido(&self) -> String {
        String::from("¡Miau!")
    }
}

fn main() {
    let p = Perro;
    let g = Gato;
    println!("{}", p.hacer_sonido());
    println!("{}", g.hacer_sonido());
}
```

```text
¡Guau!
¡Miau!
```

Tres piezas:

| Pieza | Qué hace |
|---|---|
| `trait Sonido { fn hacer_sonido(&self) -> String; }` | **Define** el contrato. La función acaba en `;`: solo dice *qué* hay que saber hacer, no *cómo*. |
| `impl Sonido for Perro { ... }` | Dice "`Perro` cumple el contrato" y escribe **cómo** lo hace. |
| `p.hacer_sonido()` | Se usa como cualquier método. |

Si vienes de TypeScript, un trait se parece a una `interface`, y `impl Sonido for Perro` a `class Perro implements Sonido`.

**Error típico: no cumplir el contrato entero.** Si dices que `Vaca` cumple `Sonido` pero no escribes el método, el compilador no te deja:

```rust
impl Sonido for Vaca {}
```

```text
error[E0046]: not all trait items implemented, missing: `hacer_sonido`
  |
1 | trait Sonido { fn hacer_sonido(&self) -> String; }
  |                --------------------------------- `hacer_sonido` from trait
2 | struct Vaca;
3 | impl Sonido for Vaca {}
  | ^^^^^^^^^^^^^^^^^^^^ missing `hacer_sonido` in implementation
```

### 2. Métodos por defecto

Un trait también puede traer métodos **ya escritos**. Quien cumple el trait los recibe gratis, y si quiere los puede **sobrescribir** (escribir su propia versión):

```rust
trait Saludo {
    fn nombre(&self) -> String;            // obligatorio

    fn saludar(&self) -> String {          // por defecto: ya tiene cuerpo
        format!("Hola, soy {}", self.nombre())
    }
}

struct Robot;
struct Pirata;

impl Saludo for Robot {
    fn nombre(&self) -> String { String::from("R2") }
    // no escribe saludar: usa la versión por defecto
}

impl Saludo for Pirata {
    fn nombre(&self) -> String { String::from("Barbanegra") }
    fn saludar(&self) -> String {          // la sobrescribe
        format!("¡Arrr! Soy {}", self.nombre())
    }
}

fn main() {
    println!("{}", Robot.saludar());
    println!("{}", Pirata.saludar());
}
```

```text
Hola, soy R2
¡Arrr! Soy Barbanegra
```

Fíjate en que `saludar` usa `self.nombre()`: el método por defecto se apoya en el obligatorio. Es un patrón muy común: el trait pide lo mínimo y construye el resto encima.

### 3. Traits para tipos que no son tuyos

A diferencia de las interfaces de TS, puedes implementar **tu** trait para tipos que ya existen, incluso `i32` o `String`:

```rust
trait Doble {
    fn doble(&self) -> Self;   // Self = "el tipo que implemente esto"
}

impl Doble for i32 {
    fn doble(&self) -> i32 { self * 2 }
}

impl Doble for String {
    fn doble(&self) -> String { format!("{self}{self}") }
}

fn main() {
    println!("{}", 21.doble());
    println!("{}", String::from("ja").doble());
}
```

```text
42
jaja
```

Hay una regla (la *regla del huérfano*): para escribir `impl Trait for Tipo`, **el trait o el tipo tiene que ser tuyo**. Puedes hacer `impl Doble for i32` (el trait es tuyo), pero no `impl Display for Vec<i32>` (ninguno de los dos es tuyo). Así se evita que dos librerías den dos versiones distintas de lo mismo.

### 4. Funciones que aceptan "cualquier cosa que cumpla el trait": `impl Trait`

El trait sirve de verdad cuando escribes una función que no pide **un tipo concreto**, sino **una capacidad**:

```rust
fn presentar(animal: &impl Sonido) {
    println!("El animal dice: {}", animal.hacer_sonido());
}

fn main() {
    presentar(&Perro);
    presentar(&Gato);
}
```

```text
El animal dice: ¡Guau!
El animal dice: ¡Miau!
```

`&impl Sonido` significa "una referencia a **cualquier tipo que cumpla `Sonido`**". A la función no le importa si es un perro o un gato: solo necesita que sepa hacer `hacer_sonido()`. Mañana creas `struct Pato` con su `impl Sonido`, y `presentar` funciona con él sin tocar nada.

**Error típico: pasar algo que no cumple el trait.**

```rust
struct Piedra;
presentar(&Piedra);
```

```text
error[E0277]: the trait bound `Piedra: Sonido` is not satisfied
  |
4 | fn main() { presentar(&Piedra); }
  |             --------- ^^^^^^^ unsatisfied trait bound
  |             |
  |             required by a bound introduced by this call
  |
help: the trait `Sonido` is not implemented for `Piedra`
```

Rust comprueba esto **al compilar**. En JS te enterarías en ejecución con un `animal.hacerSonido is not a function`.

`impl Trait` también se usa en el **retorno**: `fn crear() -> impl Sonido` significa "devuelvo algo que cumple `Sonido`, no te digo qué tipo exacto". Lo verás con iteradores en la [lección 30](../30-iteradores/README.md).

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p traits` y compara lo que sale con el código:

```text
── básico ──
(Leer más: Rust 2024, por Ana...)
🐦 @rustlang: nueva versión
── intermedio ──
4 es par, 7 es impar
── avanzado ──
¡Atención! @x: y
¡Atención! Sale Rust 1.90, por equipo de Rust
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `trait Resumen`, `Noticia`, `Tweet`, `basico()` | Definir un trait, implementarlo y sobrescribir un método por defecto |
| 🟡 Intermedio | `trait Paridad`, `impl Paridad for u32`, `intermedio()` | Un trait propio para un tipo de la librería estándar |
| 🔴 Avanzado | `notificar()`, `ultima_noticia()`, `avanzado()` | `&impl Trait` como parámetro y `impl Trait` como resultado |

`.into()` en `"Rust 2024".into()` convierte un texto fijo en `String` (se explica en la [lección 27](../27-dyn-derive-traits-estandar/README.md)). `4u32` es el número 4 escrito con su tipo pegado: hace falta para que Rust sepa que es un `u32` y encuentre `describir_paridad`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0046: not all trait items implemented` | Falta un método obligatorio en el `impl` | Escribir el método que falta |
| `E0277: the trait bound X: Trait is not satisfied` | Pasar un tipo que no cumple el trait | Añadir `impl Trait for X`, o pasar otro tipo |
| `E0599: no method named ... found` | Llamar a un método de un trait que no está implementado para ese tipo (o no está importado con `use`) | Implementarlo, o traer el trait con `use` |

## Si vienes de JS/NestJS

| TS | Rust |
|---|---|
| `interface Resumen { resumir(): string }` | `trait Resumen { fn resumir(&self) -> String; }` |
| `class Noticia implements Resumen` | `impl Resumen for Noticia` |
| No se puede añadir una interfaz a `number` | `impl Paridad for u32` sí se puede |

## Cómo funciona Rust por dentro

**El lenguaje funciona con traits.** Muchas cosas que parecen "mágicas" son traits que podrías implementar tú: `+` es el trait `Add`, `{}` es `Display`, el bucle `for` usa `Iterator`, `?` usa `From` y la limpieza al salir de un bloque es `Drop`.

**La regla del huérfano.** Puedes escribir `impl Trait for Tipo` si el trait **o** el tipo son tuyos. `impl Paridad for u32` vale (el trait es tuyo); `impl Display for Vec<i32>` no (ninguno de los dos es tuyo). Así dos librerías no pueden dar implementaciones distintas de lo mismo.

## Resumen

- **Trait** = contrato de métodos. `trait X { ... }` lo define; `impl X for Tipo` lo cumple. Puede tener métodos **por defecto**.
- Puedes implementar tus traits para cualquier tipo, incluso `u32`, mientras el trait o el tipo sea tuyo.
- **`&impl Trait`** en un parámetro = "cualquier tipo que cumpla el trait"; `-> impl Trait` = "devuelvo algo que lo cumple".

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[`impl Trait`](../../glosario/25-traits/impl-trait.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 24 · Módulos en archivos, campos privados y dependencias](../24-modulos-archivos-dependencias/README.md) · [Índice](../../README.md#hoja-de-ruta) · [26 · Genéricos →](../26-genericos/README.md)
<!-- /nav -->
