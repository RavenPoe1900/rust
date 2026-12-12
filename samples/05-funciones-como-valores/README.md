# 05 · Funciones como valores

> Rust Book: capítulo 19.4 (punteros a función), en versión simplificada · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p funciones-como-valores` · Tests: `cargo test -p funciones-como-valores`

<!-- nav -->
[← 04 · Recursividad: funciones que se llaman a sí mismas](../04-recursividad/README.md) · [Índice](../../README.md#hoja-de-ruta) · [06 · Más detalles sobre funciones →](../06-mas-sobre-funciones/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- por qué en Rust una función es un **valor** ("ciudadano de primera clase");
- la diferencia entre `doble` (la función) y `doble(4)` (su resultado);
- qué significa un tipo como `fn(i32) -> i32`;
- a guardar, pasar, devolver y meter funciones en una lista;
- un adelanto de los closures.

Conviene haber leído la [lección 02](../02-funciones/README.md) (funciones).

---

## Conceptos desde cero

### 1. Qué es

Hasta ahora has usado las funciones de una sola manera: **llamándolas**. Pero en Rust una función también es un **valor**, igual que un número o un texto. Eso significa que puedes:

- **guardarla** en una variable;
- **pasarla** a otra función como argumento;
- **devolverla** como resultado de otra función;
- **meterla** en una lista junto a otras.

Por eso se dice que en Rust las funciones son **"ciudadanos de primera clase"**: tienen los mismos derechos que cualquier otro valor.

Piensa en una función como en **una receta escrita en una tarjeta**. Puedes **cocinarla tú** (llamarla), pero también puedes **darle la tarjeta a otra persona** para que ella la cocine cuando quiera, o tener un fichero con varias tarjetas y elegir una.

### 2. La diferencia clave: `doble` y `doble(4)`

| Escribes | Qué es | En la receta |
|---|---|---|
| `doble` | **La función misma**, sin ejecutar | La tarjeta con la receta |
| `doble(4)` | **Llamar** a la función: su resultado, `8` | El plato ya cocinado |

Los paréntesis son lo que **ejecuta** la función. Sin paréntesis, solo la estás nombrando.

### 3. El tipo de una función

Si una función es un valor, tiene un tipo. El tipo describe **qué recibe y qué devuelve**:

```text
fn(i32) -> i32
│   │       │
│   │       └─ devuelve un i32
│   └─ recibe un i32
└─ "es una función"
```

| Función | Su tipo |
|---|---|
| `fn doble(n: i32) -> i32` | `fn(i32) -> i32` |
| `fn sumar(a: i32, b: i32) -> i32` | `fn(i32, i32) -> i32` |
| `fn saludar(nombre: &str)` | `fn(&str)` |

Fíjate en que el tipo **no incluye el nombre** de la función ni el de los parámetros: solo cuántos datos recibe, de qué tipo, y qué devuelve. Dos funciones distintas con la misma "forma" tienen el mismo tipo.

### 4. Ejemplo 1: guardar una función en una variable

```rust
fn doble(n: i32) -> i32 {
    n * 2
}

fn main() {
    let f = doble;
    println!("{}", f(4));
    println!("{}", doble(4));
}
```

```text
8
8
```

`let f = doble;` (sin paréntesis) guarda **la función** en `f`. Desde ese momento, `f(4)` y `doble(4)` hacen exactamente lo mismo: `f` es otro nombre para la misma receta.

### 5. Ejemplo 2: pasar una función a otra función

Esta es la utilidad principal. `aplicar` no sabe qué operación va a hacer: **la recibe como parámetro**.

```rust
fn doble(n: i32) -> i32 { n * 2 }
fn cuadrado(n: i32) -> i32 { n * n }

fn aplicar(operacion: fn(i32) -> i32, valor: i32) -> i32 {
    operacion(valor)
}

fn main() {
    println!("{}", aplicar(doble, 5));
    println!("{}", aplicar(cuadrado, 5));
}
```

```text
10
25
```

- El parámetro `operacion` tiene tipo `fn(i32) -> i32`: "cualquier función que reciba un `i32` y devuelva un `i32`".
- Dentro, `operacion(valor)` **llama** a la función que le hayan pasado.
- La misma `aplicar` hace cosas distintas según la función que reciba. Has separado **qué hacer** (la operación) de **cuándo y con qué hacerlo** (aplicar).
- Las funciones cortas se pueden escribir en una sola línea, como `doble` y `cuadrado` aquí.

### 6. Ejemplo 3: usar la función recibida varias veces

```rust
fn sumar_uno(n: i32) -> i32 { n + 1 }
fn doble(n: i32) -> i32 { n * 2 }

fn dos_veces(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn main() {
    println!("{}", dos_veces(sumar_uno, 10));
    println!("{}", dos_veces(doble, 10));
}
```

```text
12
40
```

`f(f(x))` aplica `f` a `x`, y luego otra vez al resultado: `sumar_uno(sumar_uno(10))` es 12, y `doble(doble(10))` es 40.

### 7. Ejemplo 4: devolver una función

Una función puede **elegir** otra función y devolverla. Su tipo de retorno es un tipo de función:

```rust
fn sumar(a: i32, b: i32) -> i32 { a + b }
fn restar(a: i32, b: i32) -> i32 { a - b }

fn elegir(signo: char) -> fn(i32, i32) -> i32 {
    if signo == '+' {
        sumar
    } else {
        restar
    }
}

fn main() {
    let op = elegir('+');
    println!("{}", op(10, 3));
    let op = elegir('-');
    println!("{}", op(10, 3));
}
```

```text
13
7
```

- `char` es el tipo de **un solo carácter**, escrito entre comillas simples: `'+'`, `'a'`. Lo verás en la [lección 10](../10-tipos-basicos/README.md).
- `if ... else ...` elige entre dos caminos ([lección 13](../13-condiciones-if/README.md)). Cada camino devuelve una función, **sin paréntesis**: se devuelve la receta, no el resultado.
- `elegir('+')` devuelve la función `sumar`; después, `op(10, 3)` la llama.

### 8. Ejemplo 5: una lista de funciones

```rust
fn doble(n: i32) -> i32 { n * 2 }
fn triple(n: i32) -> i32 { n * 3 }
fn cuadrado(n: i32) -> i32 { n * n }

fn main() {
    let operaciones: [fn(i32) -> i32; 3] = [doble, triple, cuadrado];
    for op in operaciones {
        println!("{}", op(4));
    }
}
```

```text
8
12
16
```

- `[doble, triple, cuadrado]` es un **array**, una lista de tamaño fijo ([lección 11](../11-tuplas-arrays/README.md)). Su tipo `[fn(i32) -> i32; 3]` se lee "3 funciones de `i32` a `i32`".
- `for op in operaciones { ... }` repite el bloque una vez por cada elemento de la lista ([lección 14](../14-bucles-rangos/README.md)). En cada vuelta, `op` es una de las funciones.

### 9. Funciones sin nombre: un adelanto de los closures

A veces la función que quieres pasar es tan pequeña que no merece un nombre. Rust permite escribirla **en el mismo sitio** donde se usa, con barras verticales `| |` para los parámetros:

```rust
fn aplicar(operacion: fn(i32) -> i32, valor: i32) -> i32 {
    operacion(valor)
}

fn main() {
    println!("{}", aplicar(|n| n + 100, 5));
}
```

```text
105
```

`|n| n + 100` significa "una función que recibe `n` y devuelve `n + 100`". Se llama **closure** y tiene poderes extra (por ejemplo, puede usar variables de fuera, cosa que una `fn` normal no puede: ver la [lección 06](../06-mas-sobre-funciones/README.md)). Se explica a fondo en la [lección 29](../29-closures/README.md).

### 10. Dónde vas a ver esto

Pasar funciones a otras funciones no es un truco raro: es de lo más usado en Rust.

- **Listas:** `numeros.into_iter().map(doble)` aplica `doble` a cada elemento de una lista ([lección 30](../30-iteradores/README.md)).
- **Servidores web:** al definir las rutas de una API se pasa **la función** que atenderá cada dirección, por ejemplo `get(listar)`, sin paréntesis. El servidor la llamará cuando llegue una petición. Lo verás en las lecciones de axum y Loco.

### 11. Errores típicos

**Pasar el resultado en vez de la función.** Con paréntesis, `doble(5)` ya es un número, no una función:

```rust
println!("{}", aplicar(doble(5), 5));
```

```text
error[E0308]: mismatched types
 --> src/main.rs:8:28
  |
8 |     println!("{}", aplicar(doble(5), 5));
  |                    ------- ^^^^^^^^ expected fn pointer, found `i32`
  |                    |
  |                    arguments to this function are incorrect
  |
  = note: expected fn pointer `fn(i32) -> i32`
                   found type `i32`
```

*expected fn pointer, found `i32`*: "esperaba una función y le has dado un número". Quita los paréntesis: `aplicar(doble, 5)`. (*fn pointer*, "puntero a función", es el nombre técnico de los tipos `fn(...)`.)

**Pasar una función con otra "forma".** `aplicar` pide una función de **un** parámetro, y `sumar` tiene dos:

```rust
fn sumar(a: i32, b: i32) -> i32 { a + b }
// ...
println!("{}", aplicar(sumar, 5));
```

```text
error[E0308]: mismatched types
 --> src/main.rs:8:28
  |
8 |     println!("{}", aplicar(sumar, 5));
  |                    ------- ^^^^^ incorrect number of function parameters
  |                    |
  |                    arguments to this function are incorrect
  |
  = note: expected fn pointer `fn(i32) -> _`
                found fn item `fn(i32, i32) -> _ {sumar}`
```

**Intentar imprimir una función.** Una función no es texto: no se puede mostrar con `{}`.

```rust
println!("{}", doble);
```

```text
error[E0277]: `fn(i32) -> i32 {doble}` doesn't implement `std::fmt::Display`
...
  = help: use parentheses to call this function: `doble(/* i32 */)`
```

El compilador adivina lo que querías: llamarla, con paréntesis.

| Error | Causa | Solución |
|---|---|---|
| `expected fn pointer, found i32` | Pasaste `doble(5)` (un resultado) donde se esperaba una función | Pasar `doble`, sin paréntesis |
| `incorrect number of function parameters` | La función pasada recibe un número distinto de datos | Pasar una función con el tipo que se pide |
| `doesn't implement std::fmt::Display` con `fn(...)` | Imprimir una función en vez de su resultado | Llamarla: `doble(4)` |

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p funciones-como-valores` y compara lo que sale con el código:

```text
── básico ──
f(4) = 8
doble(4) = 8
── intermedio ──
aplicar(doble, 5) = 10
aplicar(cuadrado, 5) = 25
dos_veces(sumar_uno, 10) = 12
dos_veces(doble, 10) = 40
── avanzado ──
elegir('+')(10, 3) = 13
elegir('-')(10, 3) = 7
op(4) = 8
op(4) = 12
op(4) = 16
aplicar(|n| n + 100, 5) = 105
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Guardar una función en una variable y llamarla |
| 🟡 Intermedio | `aplicar()`, `dos_veces()`, `intermedio()` | Recibir una función como parámetro |
| 🔴 Avanzado | `elegir()`, `avanzado()` | Devolver una función, una lista de funciones y un closure sin captura |

`elegir` usa `if ... else` ([lección 13](../13-condiciones-if/README.md)) y `avanzado` recorre la lista con `for` ([lección 14](../14-bucles-rangos/README.md)).

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `expected fn pointer, found i32` | Pasar `doble(5)` (un resultado) donde se esperaba la función | Pasar `doble`, sin paréntesis |
| `incorrect number of function parameters` | La función pasada recibe un número distinto de datos | Pasar una función con el tipo que se pide |
| `doesn't implement std::fmt::Display` con `fn(...)` | Imprimir una función en vez de su resultado | Llamarla: `doble(4)` |

## Resumen

- Una función es un **valor**: se puede guardar, pasar, devolver y meter en una lista.
- `doble` es la función; `doble(4)` es llamarla. Los paréntesis son los que la ejecutan.
- El tipo `fn(i32) -> i32` describe qué recibe y qué devuelve, sin el nombre.
- Un closure que no usa variables de fuera también sirve donde se pide un `fn(...)`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Función como valor (puntero a función)](../../glosario/05-funciones-como-valores/funcion-como-valor.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 04 · Recursividad: funciones que se llaman a sí mismas](../04-recursividad/README.md) · [Índice](../../README.md#hoja-de-ruta) · [06 · Más detalles sobre funciones →](../06-mas-sobre-funciones/README.md)
<!-- /nav -->
