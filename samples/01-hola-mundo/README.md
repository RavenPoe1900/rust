# 01 · Hola mundo: programa, comentarios, variables y tipos

> Rust Book: capítulos 1 y 3.1 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p hola-mundo` · Tests: `cargo test -p hola-mundo`

<!-- nav -->
[Índice](../../README.md#hoja-de-ruta) · [02 · Funciones →](../02-funciones/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es un programa y por qué empieza en `main`;
- cómo se escriben comentarios y para qué sirven;
- qué es una **variable** y cómo se crea con `let`;
- qué es un **tipo** y cuáles son los básicos: enteros, decimales, `bool` y texto.

No necesitas saber nada de Rust para seguirla. Cada concepto se explica antes de usarlo.

---

## Conceptos desde cero

### 1. Programa y `main`

Un **programa** es una lista de instrucciones que el ordenador ejecuta **en orden, de arriba abajo**. En Rust todo programa empieza en un bloque llamado `main`: es la puerta de entrada. Cuando ejecutas el programa, Rust busca `main` y ejecuta lo que hay dentro de sus llaves `{ }`.

El programa más pequeño posible:

```rust
fn main() {
    println!("¡Hola, mundo!");
}
```

```text
¡Hola, mundo!
```

Con varias instrucciones, se ejecutan una detrás de otra:

```rust
fn main() {
    println!("Primero");
    println!("Segundo");
    println!("Tercero");
}
```

```text
Primero
Segundo
Tercero
```

- Cada instrucción termina en `;` (punto y coma), igual que en español una frase termina en punto.
- `fn main()` es en realidad una **función** llamada `main` (se explica en la [lección 02](../02-funciones/README.md)). De momento basta con saber que ahí empieza todo.
- `println!` es una **macro** que escribe una línea en pantalla (se explica en la [lección 07](../07-macros-y-formato/README.md)).

### 2. Comentarios

Un **comentario** es texto para las personas que leen el código. El compilador lo ignora por completo. Sirve para explicar *por qué* haces algo.

```rust
// Esto es un comentario de una línea: Rust no lo ejecuta.
fn main() {
    println!("Hola"); // también puede ir al final de una línea
    // println!("Esto no se imprime porque está comentado");
}
```

```text
Hola
```

| Sintaxis | Para qué sirve |
|---|---|
| `// texto` | Comentario normal |
| `/// texto` | Documenta la función que viene debajo (aparece en la documentación generada con `cargo doc`) |
| `//! texto` | Documenta el archivo entero (así empieza [src/main.rs](src/main.rs)) |

### 3. Variables

Una **variable** es un nombre que le pones a un valor para poder usarlo después. Es como una etiqueta pegada a una caja: la caja guarda el dato y la etiqueta te permite referirte a él.

Se crea con `let`:

```rust
fn main() {
    let nombre = "Ana";
    let edad = 30;
    println!("{nombre} tiene {edad} años");
}
```

```text
Ana tiene 30 años
```

Una variable se puede usar tantas veces como quieras:

```rust
fn main() {
    let ciudad = "Bogotá";
    println!("Vivo en {ciudad}");
    println!("{ciudad} es una ciudad grande");
}
```

```text
Vivo en Bogotá
Bogotá es una ciudad grande
```

Y se puede guardar en ella el resultado de una operación:

```rust
fn main() {
    let precio = 20;
    let cantidad = 3;
    let total = precio * cantidad;
    println!("Total: {total}");
}
```

```text
Total: 60
```

- Los nombres de variables se escriben en minúsculas y con `_` entre palabras: `precio_total`, no `PrecioTotal`.
- Por defecto, una variable **no se puede cambiar** después de crearla. Cómo cambiarla (`mut`) se ve en la [lección 09](../09-variables/README.md).

### 4. Valores y tipos

Cada valor tiene un **tipo**: la clase de dato que es. El tipo decide qué puedes hacer con él (puedes multiplicar dos números, pero no dos textos). Estos son los que aparecen en esta lección:

| Valor de ejemplo | Tipo | Qué es |
|---|---|---|
| `30`, `-5` | `i32` | Número entero (sin decimales) |
| `3.14`, `50.0` | `f64` | Número con decimales |
| `true`, `false` | `bool` | Verdadero o falso |
| `"Ana"` | `&str` | Texto escrito directamente en el código |
| `format!("Hola")` | `String` | Texto creado mientras el programa se ejecuta |

- La diferencia entre `&str` y `String` se explica a fondo en la [lección 16](../16-ownership/README.md). Por ahora: `&str` es texto que ya existe y solo lees; `String` es texto que tu programa construye.
- Casi nunca hace falta escribir el tipo de una variable: Rust lo deduce (`let edad = 30;` → sabe que es `i32`). En las funciones, en cambio, **sí** es obligatorio, como verás en la [lección 02](../02-funciones/README.md).

### 5. Errores típicos de principiante

**Olvidar el `;` al final de una instrucción.** El compilador te dice dónde falta:

```rust
fn main() {
    println!("Hola")
    println!("Adiós");
}
```

```text
error: expected `;`, found `println`
 --> src/main.rs:2:21
  |
2 |     println!("Hola")
  |                     ^ help: add `;` here
3 |     println!("Adiós");
  |     ------- unexpected token
```

**Escribir mal el nombre de una variable.** Para Rust, `nombe` y `nombre` son nombres distintos. Si te equivocas, te sugiere el parecido:

```rust
fn main() {
    let nombre = "Ana";
    println!("{nombe}");
}
```

```text
error[E0425]: cannot find value `nombe` in this scope
 --> src/main.rs:3:16
  |
3 |     println!("{nombe}");
  |                ^^^^^ not found in this scope
  |
help: a local variable with a similar name exists
  |
3 |     println!("{nombre}");
  |                    +
```

**Operar con tipos que no encajan.** No se puede multiplicar un número por un texto:

```rust
fn main() {
    let edad = 30;
    let texto = "años";
    let total = edad * texto;
}
```

```text
error[E0277]: cannot multiply `{integer}` by `&str`
 --> src/main.rs:4:22
  |
4 |     let total = edad * texto;
  |                      ^ no implementation for `{integer} * &str`
```

`{integer}` significa "un número entero" y `&str` es el tipo de los textos. El tipo de cada valor decide qué operaciones admite.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p hola-mundo` y compara lo que sale con el código:

```text
── básico ──
¡Hola, mundo!
Primero
Segundo
── intermedio ──
Ana tiene 30 años
Total: 60
── avanzado ──
entero = -5
decimal = 3.14
activo = true
texto = Ana
construido = Hola, Ana
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Un programa que imprime varias líneas en orden y una línea comentada |
| 🟡 Intermedio | `intermedio()` | Variables con `let`, usarlas dentro de `{ }` y guardar el resultado de una operación |
| 🔴 Avanzado | `avanzado()` | Un valor de cada tipo básico con su tipo escrito: `i32`, `f64`, `bool`, `&str`, `String` |

Los dos tests del final usan `#[test]` y `assert_eq!`, que se explican en la [lección 08](../08-cargo-y-tests/README.md). Por ahora basta con saber que `cargo test -p hola-mundo` comprueba que los cálculos dan lo esperado.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `expected ';', found ...` | Falta el `;` al final de una instrucción | Añadir el `;` donde indica `help: add ';' here` |
| `cannot find value 'x' in this scope` + `a local variable with a similar name exists` | Nombre de variable mal escrito | Usar el nombre que sugiere el compilador |
| `cannot multiply '{integer}' by '&str'` | Operar con valores de tipos que no encajan | Operar solo con números; los textos se juntan con `format!` |

## Resumen

- Un programa empieza en `main` y ejecuta sus instrucciones en orden; cada una termina en `;`.
- Los comentarios (`//`) son para las personas: el compilador los ignora.
- Una **variable** es un nombre para un valor; se crea con `let` y se usa dentro de `{ }` en `println!`.
- Cada valor tiene un **tipo** (`i32`, `f64`, `bool`, `&str`, `String`) que decide qué se puede hacer con él.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Variable](../../glosario/09-variables/variable.md) · [Tipo](../../glosario/10-tipos-basicos/tipo.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[Índice](../../README.md#hoja-de-ruta) · [02 · Funciones →](../02-funciones/README.md)
<!-- /nav -->
