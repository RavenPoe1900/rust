# 29 · Closures

> Rust Book: capítulo 13.1 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p closures` · Tests: `cargo test -p closures`

<!-- nav -->
[← 28 · Lifetimes (tiempos de vida)](../28-lifetimes/README.md) · [Índice](../../README.md#hoja-de-ruta) · [30 · Iteradores: qué son, map, filter y pereza →](../30-iteradores/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es una **closure**: una función pequeña, sin nombre, que se escribe en el sitio donde se usa;
- cómo una closure **captura** variables de su alrededor (y una función normal no puede);
- cómo pasar closures a otras funciones, y los tres tipos: `Fn`, `FnMut` y `FnOnce`;
- qué hace **`move`**;
- la diferencia entre `fn(...)` e `impl Fn(...)`.

Conviene haber leído las lecciones [05](../05-funciones-como-valores/README.md) (funciones como valores), [17](../17-borrowing/README.md) (referencias) y [25](../25-traits/README.md) (`impl Trait`).

---

## Conceptos desde cero

### 1. El problema: funciones de usar y tirar

Para ordenar una lista de nombres de la Z a la A, el método `sort_by` necesita que le digas **cómo comparar** dos elementos. Eso es una función. Podrías escribirla aparte:

```rust
fn al_reves(a: &&str, b: &&str) -> std::cmp::Ordering {
    b.cmp(a)
}

nombres.sort_by(al_reves);
```

Pero es una función de una línea que solo se usa en un sitio. Tener que darle nombre y escribirla lejos de donde se usa es incómodo. Una **closure** permite escribirla **ahí mismo**:

```rust
let mut nombres = vec!["luis", "ana", "eva"];
nombres.sort_by(|a, b| a.cmp(b));   // de la A a la Z
println!("{:?}", nombres);
nombres.sort_by(|a, b| b.cmp(a));   // de la Z a la A
println!("{:?}", nombres);
```

```text
["ana", "eva", "luis"]
["luis", "eva", "ana"]
```

`|a, b| b.cmp(a)` es una closure: una función sin nombre que recibe `a` y `b` y devuelve `b.cmp(a)`.

### 2. Cómo se escribe una closure

Una closure es una **función anónima** (sin nombre). Los parámetros van entre barras verticales `| |` en lugar de paréntesis:

```rust
fn doble_fn(x: i32) -> i32 {        // función normal
    x * 2
}

fn main() {
    let doble = |x: i32| -> i32 { x * 2 };   // closure con todo escrito
    let doble_corto = |x| x * 2;             // lo mismo, abreviado
    println!("{} {} {}", doble_fn(5), doble(5), doble_corto(5));
}
```

```text
10 10 10
```

Comparadas pieza a pieza:

| | Función | Closure |
|---|---|---|
| Nombre | `fn doble_fn` | ninguno (se guarda en una variable si quieres: `let doble = ...`) |
| Parámetros | `(x: i32)` | `\|x: i32\|` o solo `\|x\|` |
| Tipo de retorno | `-> i32` obligatorio | opcional |
| Cuerpo | `{ x * 2 }` | `{ x * 2 }`, o sin llaves si es una sola expresión |

En la closure los tipos casi nunca hacen falta: Rust los **deduce** de cómo la usas.

Más formas:

```rust
let saludar = || println!("hola");        // sin parámetros: || vacío
let sumar = |a, b| a + b;                 // dos parámetros
let describir = |n: i32| {                // varias líneas: con llaves
    let signo = if n >= 0 { "positivo" } else { "negativo" };
    format!("{n} es {signo}")
};

saludar();
println!("{}", sumar(2, 3));
println!("{}", describir(-4));
```

```text
hola
5
-4 es negativo
```

Si vienes de JS: `|x| x * 2` es exactamente `(x) => x * 2`.

**Error típico: usar una closure con tipos distintos.** Rust deduce los tipos **con el primer uso** y ya no cambian:

```rust
let sumar = |a, b| a + b;
sumar(1, 2);       // aquí decide: a y b son enteros
sumar(1.5, 2.5);   // ❌
```

```text
error[E0308]: arguments to this function are incorrect
 --> src/main.rs:4:5
  |
4 |     sumar(1.5, 2.5);
  |     ^^^^^ ---  --- expected integer, found floating-point number
  |           |
  |           expected integer, found floating-point number
```

Una closure no es genérica: si necesitas varios tipos, escribe una función con `<T>` (lección 26).

### 3. Capturar el entorno: lo que una función no puede hacer

Las closures tienen un poder que las funciones no tienen: **pueden usar variables que están a su alrededor**. Se dice que las **capturan**:

```rust
let iva = 0.21;
let con_iva = |precio: f64| precio + precio * iva;   // usa iva, que está fuera
println!("{}", con_iva(100.0));
```

```text
121
```

`iva` no es un parámetro: la closure lo "ve" porque está definida en el mismo sitio. Una función normal no puede hacerlo:

```rust
let iva = 0.21;
fn con_iva(precio: f64) -> f64 {
    precio + precio * iva      // ❌
}
```

```text
error[E0434]: can't capture dynamic environment in a fn item
 --> src/main.rs:4:27
  |
4 |         precio + precio * iva
  |                           ^^^
  |
  = help: use the `|| { ... }` closure form instead
```

El propio compilador sugiere usar una closure. **Analogía:** una función es una receta escrita en un libro: solo usa los ingredientes que le pasas. Una closure es una nota que escribes en tu cocina: puede decir "usa la sal que hay en la encimera".

### 4. Pasar closures a funciones

El uso principal de las closures es **pasarlas a otras funciones**. Para recibir una, el parámetro se escribe con `impl Fn(...)` (el `impl Trait` de la lección 25):

```rust
fn aplicar(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn main() {
    println!("{}", aplicar(|x| x + 100, 1));
    println!("{}", aplicar(|x| x * x, 7));
    println!("{}", aplicar(doble_fn, 7));   // una función normal también vale
}
```

```text
101
49
14
```

`impl Fn(i32) -> i32` se lee: "cualquier cosa que se pueda llamar con un `i32` y devuelva un `i32`". `aplicar` no sabe qué hará `f`: eso lo decide quien la llama. Es la misma idea que `sort_by` de la sección 1.

### 5. Closures y funciones normales (`fn`)

En la [lección 05](../05-funciones-como-valores/README.md) viste que una función normal también es un valor y se puede pasar con el tipo `fn(i32) -> i32` (un **puntero a función**). ¿Qué diferencia hay con `impl Fn(i32) -> i32`?

**Un parámetro `fn(...)` solo acepta closures que no capturan nada.** Una closure que no usa variables de fuera es, en el fondo, una función normal, y Rust la convierte sola. Pero en cuanto captura algo, ya no:

```rust
fn aplicar(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn main() {
    let extra = 10;
    println!("{}", aplicar(|n| n * 2, 5));      // no captura: vale
    println!("{}", aplicar(|n| n + extra, 5));  // captura `extra`: error
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:8:28
  |
8 |     println!("{}", aplicar(|n| n + extra, 5));
  |                    ------- ^^^^^^^^^^^^^ expected fn pointer, found closure
  |                    |
  |                    arguments to this function are incorrect
  |
  = note: expected fn pointer `fn(i32) -> i32`
                found closure `{closure@src/main.rs:8:28: 8:31}`
note: closures can only be coerced to `fn` types if they do not capture any variables
 --> src/main.rs:8:36
  |
8 |     println!("{}", aplicar(|n| n + extra, 5));
  |                                    ^^^^^ `extra` captured here
```

La nota lo explica: *closures can only be coerced to `fn` types if they do not capture any variables* ("una closure solo se convierte en `fn` si no captura variables").

**Un parámetro `impl Fn(...)` acepta las tres cosas:** funciones normales, closures sin captura y closures con captura.

```rust
fn aplicar(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn doble(n: i32) -> i32 { n * 2 }

fn main() {
    let extra = 10;
    println!("{}", aplicar(doble, 5));
    println!("{}", aplicar(|n| n * 2, 5));
    println!("{}", aplicar(|n| n + extra, 5));
}
```

```text
10
10
15
```

| Tipo del parámetro | Función normal | Closure sin captura | Closure con captura |
|---|---|---|---|
| `fn(i32) -> i32` | Sí | Sí | **No** |
| `impl Fn(i32) -> i32` | Sí | Sí | Sí |

**Regla práctica:** para recibir "algo que se pueda llamar", usa `impl Fn` (o las variantes de la sección 6). Usa `fn(...)` solo cuando necesites guardar funciones en una lista o una estructura y sepas que nunca capturarán nada.

### 6. `Fn`, `FnMut` y `FnOnce`: qué hace la closure con lo que captura

Hay tres tipos de closure según lo que hacen con las variables capturadas:

| Trait | Qué hace con lo capturado | Cuántas veces se puede llamar |
|---|---|---|
| `Fn` | solo lo **lee** | todas las que quieras |
| `FnMut` | lo **modifica** | todas, pero la closure tiene que ser `mut` |
| `FnOnce` | se lo **queda** (lo mueve o lo consume) | **una sola vez** |

No eliges tú: Rust lo decide mirando el cuerpo de la closure.

**`Fn`: solo lee.**

```rust
let mensaje = String::from("hola");
let leer = || println!("{mensaje}");
leer();
leer();
println!("sigo teniendo {mensaje}");
```

```text
hola
hola
sigo teniendo hola
```

**`FnMut`: modifica.** La closure cambia `contador`, así que la variable que la guarda tiene que ser `mut`:

```rust
let mut contador = 0;
let mut incrementar = || contador += 1;
incrementar();
incrementar();
println!("contador = {contador}");
```

```text
contador = 2
```

Si olvidas el `mut`, el compilador te dice exactamente dónde ponerlo:

```text
error[E0596]: cannot borrow `incrementar` as mutable, as it is not declared as mutable
 --> src/main.rs:4:5
  |
3 |     let incrementar = || contador += 1;
  |                          -------- calling `incrementar` requires mutable binding due to mutable borrow of `contador`
4 |     incrementar();
  |     ^^^^^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
3 |     let mut incrementar = || contador += 1;
  |         +++
```

**`FnOnce`: se queda con lo capturado.** Esta closure devuelve `nombre`, así que lo entrega y ya no lo tiene. No se puede llamar dos veces:

```rust
let nombre = String::from("Rust");
let consumir = move || nombre;
let a = consumir();
let b = consumir();   // ❌ nombre ya se entregó
```

```text
error[E0382]: use of moved value: `consumir`
 --> src/main.rs:5:13
  |
4 |     let a = consumir();
  |             ---------- `consumir` moved due to this call
5 |     let b = consumir();
  |             ^^^^^^^^ value used here after move
  |
note: closure cannot be invoked more than once because it moves the variable `nombre` out of its environment
```

**Al recibir una closure** eliges cuál pides. `FnMut` para algo que se llamará varias veces y puede cambiar cosas:

```rust
fn repetir(mut f: impl FnMut(), veces: usize) {
    for _ in 0..veces {
        f();
    }
}

let mut veces = 0;
repetir(|| veces += 1, 5);
println!("veces = {veces}");
```

```text
veces = 5
```

Regla para elegir: pide **`Fn`** si puedes, **`FnMut`** si la closure necesita cambiar cosas y **`FnOnce`** si solo la vas a llamar una vez.

### 7. `move`: que la closure se lleve sus variables

Por defecto, una closure toma **prestadas** (con `&`) las variables que captura. A veces eso no sirve, porque la closure va a vivir más que la variable. Pasa al **devolver** una closure:

```rust
fn multiplicador(factor: i32) -> impl Fn(i32) -> i32 {
    |x| x * factor
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `factor`, which is owned by the current function
 --> src/main.rs:2:5
  |
2 |     |x| x * factor
  |     ^^^     ------ `factor` is borrowed here
  |     |
  |     may outlive borrowed value `factor`
  |
help: to force the closure to take ownership of `factor` (and any other referenced variables), use the `move` keyword
  |
2 |     move |x| x * factor
  |     ++++
```

`factor` muere al acabar `multiplicador`, pero la closure sale de la función y sigue viva: tendría un préstamo colgando (lección 28). **`move`** hace que la closure **se lleve** las variables en vez de tomarlas prestadas:

```rust
fn multiplicador(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

let triple = multiplicador(3);
let doble = multiplicador(2);
println!("{} {}", triple(7), doble(7));
```

```text
21 14
```

Cada closure guarda **su propia copia** de `factor`: `triple` tiene un 3 y `doble` un 2. Es una "fábrica de funciones".

Con un `String`, `move` lo traslada dentro de la closure (como en la lección 16), y fuera ya no se puede usar:

```rust
let nombre = String::from("Rust");
let consumir = move || nombre + "!";
println!("{}", consumir());
println!("{nombre}");   // ❌
```

```text
error[E0382]: borrow of moved value: `nombre`
3 |     let consumir = move || nombre + "!";
  |                    ------- ------ variable moved due to use in closure
  |                    |
  |                    value moved into closure here
4 |     println!("{}", consumir());
5 |     println!("{nombre}");
  |                ^^^^^^ value borrowed here after move
```

Lo verás muchísimo en hilos ([lección 36](../36-concurrencia/README.md)) y en async ([lección 37](../37-async-tokio/README.md)), donde la closure se ejecuta en otro sitio y tiene que llevarse sus datos.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p closures` y compara lo que sale con el código:

```text
── básico ──
5 42
¿20 es mayor? true
── intermedio ──
aplicar: 101
contador = 3
Rust!
── avanzado ──
triple(7) = 21
[("ana", 30), ("eva", 35), ("luis", 25)]
[("luis", 25), ("ana", 30), ("eva", 35)]
aplicar_puntero sin captura: 10
aplicar (impl Fn) con captura: 15
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Sintaxis de closures y captura del entorno |
| 🟡 Intermedio | `aplicar()`, `repetir()`, `consumir()`, `intermedio()` | `Fn`, `FnMut` y `FnOnce` |
| 🔴 Avanzado | `multiplicador()`, `aplicar_puntero()`, `avanzado()` | Devolver una closure con `move`, `sort_by` y `fn(...)` frente a `impl Fn` |

`a.0.cmp(b.0)` compara dos textos y devuelve si el primero va antes, igual o después; `sort_by` usa esa respuesta para ordenar. La línea comentada con `// ❌` al final de `intermedio()` es el error que verías al usar `nombre` después de que la closure `move` se lo llevara.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0434: can't capture dynamic environment in a fn item` | Una función normal usa una variable de fuera | Convertirla en closure |
| `E0596: cannot borrow ... as mutable` | Closure que modifica algo, guardada sin `mut` | `let mut nombre = || ...` |
| `E0382: use of moved value` al llamar a una closure | Llamar dos veces a una `FnOnce` | No consumir lo capturado (clonarlo dentro), o llamarla una vez |
| `E0373: closure may outlive the current function` | Devolver una closure o mandarla a un hilo sin `move` | Añadir `move` |
| `expected fn pointer, found closure` | Pasar una closure que captura a un parámetro `fn(...)` | Cambiar el parámetro a `impl Fn(...)` |

## Si vienes de JS

| JS | Rust |
|---|---|
| `(x) => x * 2` | `\|x\| x * 2` |
| `() => console.log("hola")` | `\|\| println!("hola")` |
| Las arrow functions capturan siempre por referencia | Las closures prestan por defecto; `move` para que se las lleven |

## Cómo funciona Rust por dentro

**Una closure es un struct invisible.** El compilador crea un struct con las variables capturadas como campos (por referencia o por valor) y le implementa `Fn`, `FnMut` o `FnOnce`. Llamar a la closure es llamar a un método de ese struct. Por eso **cada closure tiene su propio tipo**, distinto de cualquier otro, y por eso se reciben con `impl Fn` o genéricos.

**Sin coste extra.** Como cada closure es un tipo concreto, la monomorfización ([lección 26](../26-genericos/README.md)) crea una versión de `aplicar` para cada closure y la integra en el código.

## Resumen

- **Closure** = función sin nombre escrita en el sitio: `|x| x * 2`. Los tipos se deducen del primer uso.
- Las closures **capturan** variables de su alrededor; las funciones `fn` no pueden.
- Se pasan a funciones con `impl Fn(...)`. Según lo que hacen con lo capturado son **`Fn`** (leen), **`FnMut`** (modifican) o **`FnOnce`** (se lo quedan; una sola llamada).
- **`move`** hace que la closure se lleve sus variables; necesario al devolverla o mandarla a otro hilo.
- Un parámetro `fn(...)` solo acepta closures sin captura; `impl Fn(...)` acepta todas.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Captura](../../glosario/29-closures/captura.md) · [Closure](../../glosario/29-closures/closure.md) · [`Fn` / `FnMut` / `FnOnce`](../../glosario/29-closures/fn-fnmut-fnonce.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 28 · Lifetimes (tiempos de vida)](../28-lifetimes/README.md) · [Índice](../../README.md#hoja-de-ruta) · [30 · Iteradores: qué son, map, filter y pereza →](../30-iteradores/README.md)
<!-- /nav -->
