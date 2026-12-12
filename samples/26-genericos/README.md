# 26 · Genéricos

> Rust Book: capítulos 10.1 y 10.2 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p genericos` · Tests: `cargo test -p genericos`

<!-- nav -->
[← 25 · Traits](../25-traits/README.md) · [Índice](../../README.md#hoja-de-ruta) · [27 · dyn, derive y traits estándar →](../27-dyn-derive-traits-estandar/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué problema resuelven los **genéricos**;
- cómo escribir funciones genéricas (`<T>`);
- qué son los **trait bounds** (`T: PartialOrd`) y `where`;
- cómo escribir **structs genéricos** y métodos solo para un tipo concreto;
- qué es una *blanket impl*.

Conviene haber leído la [lección 25](../25-traits/README.md) (traits).

---

## Conceptos desde cero

### 1. El problema que resuelven los genéricos

Imagina que quieres una función que devuelva el número más grande de una lista:

```rust
fn mayor_i32(lista: &[i32]) -> i32 {
    let mut max = lista[0];
    for &x in lista {
        if x > max {
            max = x;
        }
    }
    max
}
```

Funciona con `i32`. Pero si le pasas decimales:

```rust
mayor_i32(&[1.5, 2.0]);
```

```text
error[E0308]: mismatched types
  |
6 | fn main() { println!("{}", mayor_i32(&[1.5, 2.0])); }
  |                                        ^^^ expected `i32`, found floating-point number
```

Tendrías que copiar la función entera y cambiar el tipo: `mayor_f64`, `mayor_char`, `mayor_u8`... El código es **idéntico** salvo el tipo. Los **genéricos** existen para escribirlo una sola vez.

### 2. Funciones genéricas: `<T>`

Un **genérico** es un **hueco para un tipo**. En vez de escribir `i32`, escribes una letra (por convención `T`, de *type*), y quien llama a la función decide qué tipo va en el hueco:

```rust
fn primero<T>(lista: &[T]) -> &T {
    &lista[0]
}

fn main() {
    println!("{}", primero(&[10, 20, 30]));       // T = i32
    println!("{}", primero(&["ana", "luis"]));    // T = &str
}
```

```text
10
ana
```

Cómo se lee `fn primero<T>(lista: &[T]) -> &T`:

- `<T>` → "esta función tiene un hueco de tipo que llamo `T`";
- `lista: &[T]` → "recibe una lista de cosas de tipo `T`";
- `-> &T` → "devuelve una referencia a una cosa de ese mismo tipo `T`".

No hace falta decir cuál es `T` al llamar: Rust lo deduce de lo que le pasas. Si vienes de TS, es exactamente el `function primero<T>(lista: T[]): T` que ya conoces.

**Analogía:** un molde de galletas. El molde (la función genérica) es siempre el mismo; la masa (el tipo) cambia: chocolate, vainilla, limón.

### 3. Trait bounds: condiciones para el genérico

Ahora intenta la función `mayor` genérica:

```rust
fn mayor<T>(lista: &[T]) -> &T {
    let mut max = &lista[0];
    for x in lista {
        if x > max {
            max = x;
        }
    }
    max
}
```

```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:14
  |
4 |         if x > max {
  |            - ^ --- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn mayor<T: std::cmp::PartialOrd>(lista: &[T]) -> &T {
  |           ++++++++++++++++++++++
```

El compilador tiene razón: `T` puede ser **cualquier** tipo, y no todos los tipos se pueden comparar con `>` (¿qué es "mayor" entre dos `Perro`?). Hay que decirle: "`T` puede ser cualquier tipo, **siempre que se pueda comparar**". Eso es un **trait bound** (una restricción):

```rust
fn mayor<T: PartialOrd + Copy>(lista: &[T]) -> T {
    let mut max = lista[0];
    for &x in lista {
        if x > max {
            max = x;
        }
    }
    max
}

fn main() {
    println!("{}", mayor(&[3, 9, 2]));
    println!("{}", mayor(&[1.5, 0.2]));
    println!("{}", mayor(&['a', 'z', 'm']));
}
```

```text
9
1.5
z
```

- `T: PartialOrd` → "`T` tiene que cumplir el trait `PartialOrd`", que es el trait de los tipos comparables con `<` y `>`.
- `+ Copy` → "y además `Copy`", para poder copiar el valor con `max = lista[0]` (lección 16). Se pueden encadenar tantos como hagan falta con `+`.

Otro ejemplo, con `Display` (el trait de lo que se puede mostrar con `{}`):

```rust
use std::fmt::Display;

fn anunciar<T: Display>(valor: T) {
    println!("📢 {valor}");
}

fn main() {
    anunciar(42);
    anunciar("oferta");
    anunciar(3.5);
}
```

```text
📢 42
📢 oferta
📢 3.5
```

Así encajan las dos ideas: **el genérico dice "cualquier tipo"; el trait bound dice "pero que sepa hacer esto"**.

**`where` para condiciones largas.** Cuando hay muchas, se pueden mover debajo de la firma para que se lea mejor. Las dos formas son idénticas:

```rust
fn describir<T: Display, U: Display + Clone>(a: T, b: U) -> String { ... }

fn describir<T, U>(a: T, b: U) -> String
where
    T: Display,
    U: Display + Clone,
{ ... }
```

**`impl Trait` es un atajo de lo mismo.** `fn presentar(animal: &impl Sonido)` es otra forma de escribir `fn presentar<T: Sonido>(animal: &T)`.

### 4. Structs genéricos

Los structs también pueden tener huecos de tipo. Una caja que puede guardar cualquier cosa:

```rust
#[derive(Debug)]
struct Caja<T> {
    contenido: T,
}

impl<T> Caja<T> {
    fn abrir(self) -> T {
        self.contenido
    }
}

fn main() {
    let a = Caja { contenido: 5 };          // Caja<i32>
    let b = Caja { contenido: "texto" };    // Caja<&str>
    println!("{:?} {:?}", a, b);
    println!("{}", a.abrir() + 1);
}
```

```text
Caja { contenido: 5 } Caja { contenido: "texto" }
6
```

`impl<T> Caja<T>` se lee "para cualquier `T`, estos son los métodos de `Caja<T>`".

Con **varios huecos** distintos:

```rust
#[derive(Debug)]
struct Par<A, B> {
    izquierda: A,
    derecha: B,
}

let p = Par { izquierda: "edad", derecha: 30 };
println!("{:?}", p);
```

```text
Par { izquierda: "edad", derecha: 30 }
```

**Ya los conoces:** `Vec<T>`, `Option<T>`, `Result<T, E>` y `HashMap<K, V>` son structs y enums genéricos de la librería estándar. `Vec<String>` es "un `Vec` con el hueco rellenado con `String`".

**Una `Caja<i32>` y una `Caja<String>` son tipos distintos:**

```rust
let c = Caja { contenido: 5 };
let d: Caja<String> = c;   // ❌
```

```text
error[E0308]: mismatched types
  = note: expected struct `Caja<String>`
             found struct `Caja<{integer}>`
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p genericos` y compara lo que sale con el código:

```text
── básico ──
mayor de enteros: Some(9)
mayor de letras: Some('z')
mayor de una lista vacía: None
── intermedio ──
1 y dos
x y 3.5
── avanzado ──
suma = 7, distancia = 5
punto de enteros: suma = 3
HOLA! 42!
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `mayor()`, `basico()` | Una función genérica con bounds, usada con enteros y con letras |
| 🟡 Intermedio | `describir()`, `intermedio()` | Dos genéricos y `where` |
| 🔴 Avanzado | `Punto<T>`, `trait Gritar`, `avanzado()` | Struct genérico, `impl Punto<f64>` y una *blanket impl* |

**Del código, lo que no se ha explicado arriba:**
- `mayor` devuelve `Option<T>` en vez de `T`, para no detener el programa con una lista vacía. `lista.first()?` saca el primer elemento o devuelve `None` (el `?` con `Option`, [lección 19](../19-enums/README.md)). `mayor::<i32>(&[])` usa el *turbofish* `::<i32>` para decir el tipo a mano, porque con una lista vacía Rust no puede deducirlo.
- `impl Punto<f64> { ... }` escribe métodos **solo** para `Punto<f64>`: `distancia_al_origen` existe en un punto con decimales, pero no en uno con enteros.
- `impl<T: std::ops::Add<Output = T> + Copy> Punto<T>`: `Add` es el trait del operador `+`. El bound dice "si `T` se puede sumar, `Punto<T>` tiene `suma_coordenadas`".
- **Blanket impl** (`impl<T: Display> Gritar for T`): implementa `Gritar` para **todos** los tipos que cumplan `Display` de una vez. Por eso `"hola".gritar()` y `42.gritar()` funcionan sin escribir un `impl` para cada uno.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0369: binary operation > cannot be applied to type T` | Usar una operación con un genérico sin el bound | Añadir el bound que sugiere el compilador (`T: PartialOrd`) |
| `E0277: the trait bound T: Trait is not satisfied` | Llamar a la función genérica con un tipo que no cumple el bound | Usar otro tipo o implementar el trait |
| `E0282: type annotations needed` | Rust no puede deducir `T` (por ejemplo, con una lista vacía) | Escribir el tipo con el turbofish: `mayor::<i32>(&[])` |

## Si vienes de JS/NestJS

| TS | Rust |
|---|---|
| `function f<T>(x: T)` | `fn f<T>(x: T)` |
| `<T extends Comparable>` | `<T: PartialOrd>` |
| Los genéricos desaparecen al compilar (solo comprueban tipos) | Los genéricos generan código real para cada tipo |

## Cómo funciona Rust por dentro

**Monomorfización.** Cuando usas `mayor(&[3, 9])` y `mayor(&['a', 'z'])`, el compilador genera **dos funciones reales**: una para `i32` y otra para `char`, como si las hubieras escrito a mano. Por eso los genéricos son igual de rápidos que el código normal. El precio: más tiempo de compilación y un ejecutable algo más grande.

**Los bounds se comprueban una vez.** El cuerpo de `mayor<T: PartialOrd + Copy>` se comprueba contra el contrato (`PartialOrd + Copy`), no contra cada tipo con el que se usa. Si compila, funciona con cualquier tipo que cumpla el contrato.

## Resumen

- **Genérico `<T>`** = un hueco para un tipo; escribes el código una vez y sirve para muchos tipos.
- **Trait bound `T: Trait`** = "cualquier tipo, siempre que cumpla esto". Varios con `+`, o aparte con `where`.
- Los structs también pueden ser genéricos, y `impl Punto<f64>` añade métodos solo para un tipo concreto.
- Los genéricos no cuestan nada al ejecutar: el compilador genera una versión por tipo.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Genérico](../../glosario/26-genericos/generico.md) · [Monomorfización](../../glosario/26-genericos/monomorfizacion.md) · [Trait bound](../../glosario/26-genericos/trait-bound.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 25 · Traits](../25-traits/README.md) · [Índice](../../README.md#hoja-de-ruta) · [27 · dyn, derive y traits estándar →](../27-dyn-derive-traits-estandar/README.md)
<!-- /nav -->
